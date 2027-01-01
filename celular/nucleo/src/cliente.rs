//! O lado do celular. A tela fala so com este endereco dentro do proprio aparelho (127.0.0.1, com um segredo novo a cada
//! abertura); daqui os pedidos seguem criptografados ate o PC.
use crate::fio;
use iroh::endpoint::{presets, Connection, QuicTransportConfig, RecvStream};
use iroh::{Endpoint, EndpointAddr, EndpointId, SecretKey, TransportAddr};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::Mutex as Trava;

pub type R<T> = Result<T, String>;
pub const FORA: &str = "fora";
pub const BARRADO: &str = "barrado";

pub struct Config {
    /// Onde ficam os dados do app e onde ficam os arquivos que podem ser refeitos.
    pub pasta: PathBuf,
    pub cache: PathBuf,
    pub chave: [u8; 32],
    pub versao: String,
}

pub struct Cel {
    pub cfg: Config,
    pub segredo: String,
    ponta: Trava<Option<Endpoint>>,
    con: Trava<Option<Connection>>,
    falhou: Mutex<Option<Instant>>,
    /// O PC em que ja entrou.
    pc: Mutex<Option<Value>>,
    /// O PC do codigo lido agora, antes de entrar.
    novo: Mutex<Option<Value>>,
    pub baixa: Mutex<std::collections::HashMap<String, Value>>,
}

pub fn segredo(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("sem numeros aleatorios");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn sha(b: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// O que veio no codigo da tela do PC: `tsuzuku://parear?k=PC&c=CODIGO&n=NOME&a=ENDERECOS&r=PONTE`.
pub fn le_link(l: &str) -> R<Value> {
    let ruim = "Esse código não é do Tsuzuku. Leia o que aparece em Ajustes, Celular, no PC.";
    let q = l.trim().strip_prefix("tsuzuku://parear?").ok_or(ruim)?;
    let mut o = serde_json::Map::new();
    for p in q.split('&') {
        let (k, v) = p.split_once('=').ok_or(ruim)?;
        if ["k", "c", "n", "a", "r"].contains(&k) && v.len() < 400 {
            o.insert(k.into(), json!(crate::http::abre(v)));
        }
    }
    let v = Value::Object(o);
    v["k"].as_str().and_then(|k| k.parse::<EndpointId>().ok()).ok_or(ruim)?;
    v["c"].as_str().filter(|c| c.len() == 32).ok_or(ruim)?;
    Ok(v)
}

fn endereco(pc: &Value) -> R<EndpointAddr> {
    let id: EndpointId = pc["k"].as_str().unwrap_or("").parse().map_err(|_| "O código guardado está ruim. Leia de novo.")?;
    let mut a: Vec<TransportAddr> = pc["a"].as_str().unwrap_or("").split(',').filter_map(|x| x.parse().ok()).map(TransportAddr::Ip).collect();
    if let Some(r) = pc["r"].as_str().and_then(|x| x.parse().ok()) {
        a.push(TransportAddr::Relay(r));
    }
    Ok(EndpointAddr::from_parts(id, a))
}

/// Uma rede de casa: o caminho que nao sai para a internet.
fn de_casa(a: std::net::IpAddr) -> bool {
    match a {
        std::net::IpAddr::V4(i) => i.is_private() || i.is_loopback() || i.is_link_local(),
        std::net::IpAddr::V6(i) => i.is_loopback() || i.to_ipv4_mapped().is_some_and(|x| de_casa(x.into())) || (i.segments()[0] & 0xfe00) == 0xfc00 || (i.segments()[0] & 0xffc0) == 0xfe80,
    }
}

impl Cel {
    pub fn novo(cfg: Config) -> Arc<Cel> {
        let _ = std::fs::create_dir_all(&cfg.pasta);
        let _ = std::fs::create_dir_all(cfg.cache.join("guarda"));
        let pc = std::fs::read(cfg.pasta.join("pc.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
        Arc::new(Cel { cfg, segredo: segredo(16), ponta: Trava::new(None), con: Trava::new(None), falhou: Mutex::new(None), pc: Mutex::new(pc), novo: Mutex::new(None), baixa: Mutex::default() })
    }

    pub fn pareado(&self) -> Option<Value> {
        self.pc.lock().unwrap().clone()
    }

    async fn ponta(&self) -> R<Endpoint> {
        let mut p = self.ponta.lock().await;
        if let Some(x) = p.as_ref().filter(|x| !x.is_closed()) {
            return Ok(x.clone());
        }
        let t = QuicTransportConfig::builder().max_concurrent_bidi_streams(0u32.into()).max_concurrent_uni_streams(0u32.into()).keep_alive_interval(Duration::from_secs(10)).build();
        let x = Endpoint::builder(presets::N0).secret_key(SecretKey::from_bytes(&self.cfg.chave)).transport_config(t).bind().await.map_err(|e| e.to_string())?;
        *p = Some(x.clone());
        Ok(x)
    }

    /// A conversa com o PC, abrindo se preciso. Quem chega junto espera a mesma tentativa.
    async fn con(&self) -> R<Connection> {
        let mut c = self.con.lock().await;
        if let Some(x) = c.as_ref() {
            match x.close_reason() {
                None => return Ok(x.clone()),
                Some(r) if barrou(&r) => {
                    *c = None;
                    return Err(BARRADO.into());
                }
                _ => *c = None,
            }
        }
        // acabou de falhar: os outros pedidos da tela nao esperam tudo de novo
        if self.falhou.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return Err(FORA.into());
        }
        let pc = self.novo.lock().unwrap().clone().or_else(|| self.pareado()).ok_or("sem pc")?;
        let e = self.ponta().await?;
        let r = tokio::time::timeout(Duration::from_secs(15), e.connect(endereco(&pc)?, fio::ALPN)).await;
        match r {
            Ok(Ok(x)) => {
                *self.falhou.lock().unwrap() = None;
                *c = Some(x.clone());
                Ok(x)
            }
            r => {
                if cfg!(debug_assertions) {
                    eprintln!("nao conectou: {:?}", r.map(|x| x.err().map(|e| e.to_string())));
                }
                *self.falhou.lock().unwrap() = Some(Instant::now());
                Err(FORA.into())
            }
        }
    }

    /// Um pedido ao PC. Devolve o cabecalho e o resto, para ler aos poucos.
    pub async fn pede(&self, m: &str, p: &str, faixa: Option<&str>, corpo: &Value) -> R<(Value, RecvStream)> {
        let mut vez = 0;
        loop {
            let c = self.con().await?;
            let r = tokio::time::timeout(Duration::from_secs(45), async {
                let (mut s, mut r) = c.open_bi().await.map_err(|e| e.to_string())?;
                let mut v = json!({"m": m, "p": p});
                if let Some(f) = faixa { v["r"] = json!(f); }
                if !corpo.is_null() { v["b"] = corpo.clone(); }
                fio::manda(&mut s, &v).await?;
                let _ = s.finish();
                fio::recebe(&mut r, 64 << 10).await.map(|h| (h, r))
            }).await;
            match r {
                Ok(Ok(x)) => return Ok(x),
                Ok(Err(e)) => {
                    let Some(f) = c.close_reason() else { return Err(e) };
                    *self.con.lock().await = None;
                    if barrou(&f) {
                        return Err(BARRADO.into());
                    }
                    // a rede mudou no meio: tenta mais uma vez, mas nunca repete o que grava
                    vez += 1;
                    if vez > 1 || m != "GET" {
                        return Err(FORA.into());
                    }
                }
                Err(_) => {
                    c.close(0u32.into(), b"");
                    *self.con.lock().await = None;
                    return Err(FORA.into());
                }
            }
        }
    }

    /// Um pedido pequeno, com a resposta inteira em JSON.
    pub async fn json(&self, m: &str, p: &str, corpo: &Value) -> R<(u16, Value)> {
        let (h, mut r) = self.pede(m, p, None, corpo).await?;
        let b = r.read_to_end(8 << 20).await.map_err(|_| FORA)?;
        Ok((h["s"].as_u64().unwrap_or(500) as u16, serde_json::from_slice(&b).unwrap_or_default()))
    }

    pub async fn solta(&self) {
        if let Some(c) = self.con.lock().await.take() {
            c.close(0u32.into(), b"");
        }
        *self.falhou.lock().unwrap() = None;
    }

    /// O app foi para o fundo: nada fica aberto gastando bateria.
    pub async fn dorme(&self) {
        self.solta().await;
        if let Some(e) = self.ponta.lock().await.take() {
            e.close().await;
        }
    }

    pub async fn rede(&self) {
        *self.falhou.lock().unwrap() = None;
        let e = self.ponta.lock().await.clone();
        if let Some(e) = e {
            e.network_change().await;
        }
    }

    pub async fn caminho(&self) -> Value {
        // a trava fica presa enquanto procura o PC: a tela nao espera por isso
        let Ok(g) = self.con.try_lock() else { return Value::Null };
        let Some(c) = g.as_ref().filter(|c| c.close_reason().is_none()) else { return Value::Null };
        let l = c.paths();
        let p = l.iter().find(|p| p.is_selected()).or_else(|| l.iter().next());
        p.map(|p| match p.remote_addr() {
            TransportAddr::Ip(i) if de_casa(i.ip()) => json!("casa"),
            TransportAddr::Ip(_) => json!("direto"),
            _ => json!("ponte"),
        }).unwrap_or_default()
    }

    pub async fn parear(&self, link: &str) -> R<Value> {
        let v = le_link(link)?;
        self.solta().await;
        *self.novo.lock().unwrap() = Some(v.clone());
        let r = self.json("POST", "/ola", &json!({"c": v["c"]})).await;
        match r {
            Ok((200, x)) => Ok(json!({"nome": x["nome"]})),
            Ok((_, x)) => { self.esquece_novo().await; Err(x["erro"].as_str().unwrap_or("Não deu certo. Leia o código de novo.").into()) }
            Err(e) => { self.esquece_novo().await; Err(if e == BARRADO { "Esse código já venceu. Abra Ajustes, Celular, no PC para ver o novo.".into() } else { e }) }
        }
    }

    async fn esquece_novo(&self) {
        *self.novo.lock().unwrap() = None;
        self.solta().await;
    }

    pub async fn entrar(&self, b: &Value) -> R<(u16, Value)> {
        let c = self.novo.lock().unwrap().as_ref().map(|v| v["c"].clone()).ok_or("Leia o código do PC primeiro.")?;
        self.json("POST", "/entrar", &json!({"c": c, "usuario": b["usuario"], "senha": b["senha"], "nome": b["nome"]})).await
    }

    /// Fica perguntando se a pessoa ja clicou em Permitir no PC.
    pub async fn espera(&self) -> R<Value> {
        let (_, v) = self.json("GET", "/espera", &Value::Null).await?;
        if v["r"] == true {
            let n = self.novo.lock().unwrap().take();
            if let Some(mut n) = n {
                n.as_object_mut().map(|o| o.remove("c"));
                self.grava(Some(n))?;
            }
        } else if v["r"] == false {
            self.esquece_novo().await;
        }
        Ok(v)
    }

    fn grava(&self, pc: Option<Value>) -> R<()> {
        let f = self.cfg.pasta.join("pc.json");
        match &pc {
            Some(v) => std::fs::write(&f, v.to_string()).map_err(|_| "O celular está sem espaço.")?,
            None => { let _ = std::fs::remove_file(&f); }
        }
        *self.pc.lock().unwrap() = pc;
        Ok(())
    }

    /// Sai deste celular: esquece o PC e apaga tudo o que ficou guardado aqui.
    pub async fn sair(&self, avisa: bool) {
        if avisa {
            let _ = tokio::time::timeout(Duration::from_secs(4), self.json("POST", "/sair", &json!({}))).await;
        }
        self.solta().await;
        *self.novo.lock().unwrap() = None;
        let _ = self.grava(None);
        let _ = std::fs::remove_dir_all(self.cfg.cache.join("guarda"));
        let _ = std::fs::remove_dir_all(self.cfg.cache.join("envio"));
        let _ = std::fs::create_dir_all(self.cfg.cache.join("guarda"));
    }

    /// Baixa um clipe para o celular, contando quanto falta.
    pub async fn baixar(self: Arc<Self>, id: String, nome: String, q: String) -> R<()> {
        use tokio::io::AsyncWriteExt;
        let diz = |v: Value| { self.baixa.lock().unwrap().insert(id.clone(), v); };
        diz(json!({"pct": 0}));
        let r: R<PathBuf> = async {
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) { return Err("Clipe inválido.".into()); }
            let limpo: String = nome.chars().filter(|c| c.is_alphanumeric() || " .-_()".contains(*c)).take(80).collect::<String>().trim_matches([' ', '.']).to_string();
            let d = self.cfg.cache.join("envio");
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).map_err(|_| "O celular está sem espaço.")?;
            let f = d.join(format!("{}.mp4", if limpo.is_empty() { "Clipe" } else { &limpo }));
            let (h, mut r) = self.pede("GET", &format!("/video/{id}{}", match q.as_str() { "menor" => "?q=menor", "leve" => "?q=leve", _ => "" }), None, &Value::Null).await?;
            if h["s"].as_u64().unwrap_or(0) / 100 != 2 { return Err("Esse clipe não está mais no PC.".into()); }
            let total = h["n"].as_u64().unwrap_or(0);
            let mut a = tokio::fs::File::create(&f).await.map_err(|_| "O celular está sem espaço.")?;
            let (mut n, mut b, mut p) = (0u64, vec![0u8; 256 << 10], 0);
            while let Some(k) = r.read(&mut b).await.map_err(|_| FORA)? {
                a.write_all(&b[..k]).await.map_err(|_| "O celular está sem espaço.")?;
                n += k as u64;
                let q = (n * 100 / total.max(1)).min(99);
                if q != p { p = q; diz(json!({"pct": q})); }
            }
            a.flush().await.map_err(|_| "O celular está sem espaço.")?;
            if n != total { return Err(FORA.into()); }
            Ok(f)
        }.await;
        match r {
            Ok(f) => { diz(json!({"pct": 100, "arquivo": f.display().to_string()})); Ok(()) }
            Err(e) => { diz(json!({"erro": e})); Err(e) }
        }
    }
}

fn barrou(r: &iroh::endpoint::ConnectionError) -> bool {
    matches!(r, iroh::endpoint::ConnectionError::ApplicationClosed(c) if c.error_code == fio::NAO_PODE.into())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn link() {
        let k = SecretKey::generate().public();
        let v = le_link(&format!("tsuzuku://parear?k={k}&c={}&n=PC%20do%20Krul&a=192.168.0.2:4000,[::1]:5", "a".repeat(32))).unwrap();
        assert_eq!(v["n"], "PC do Krul");
        assert_eq!(endereco(&v).unwrap().ip_addrs().count(), 2);
        for r in ["https://x.com", "tsuzuku://parear?k=abc&c=1", "tsuzuku://parear?", "", &format!("tsuzuku://parear?k={k}&c=curto")] {
            assert!(le_link(r).is_err(), "{r}");
        }
        assert!(de_casa("192.168.1.9".parse().unwrap()) && !de_casa("8.8.8.8".parse().unwrap()));
    }
}
