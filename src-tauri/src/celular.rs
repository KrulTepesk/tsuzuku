//! O Tsuzuku do celular. O PC atende por uma conversa criptografada de ponta a ponta (iroh): cada aparelho tem a propria chave,
//! e so entra quem a pessoa permitiu aqui. Quem nao foi permitido so passa daqui com um codigo de 5 minutos lido na tela do PC,
//! o usuario e a senha certos e um clique em Permitir.
//!
//! O celular pede coisas por nome (um clipe pelo codigo dele), nunca por caminho, e nada daqui apaga arquivo.
use crate::{corte, db, imagens, local, lp, obras, partidas, player, sys, update, App, R};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tsuzuku_cel::fio;
use tsuzuku_cel::iroh::endpoint::{presets, Connection, QuicTransportConfig, RecvStream, SendStream};
use tsuzuku_cel::iroh::{Endpoint, SecretKey};

const CODIGO_VALE: Duration = Duration::from_secs(300);
const PEDIDO_VALE: Duration = Duration::from_secs(120);
const ERROS: i64 = 5;
const TRAVA: i64 = 15 * 60;

struct Pedido {
    id: String,
    nome: String,
    numero: String,
    ok: Option<bool>,
    quando: Instant,
}

#[derive(Default)]
struct Estado {
    rt: Option<tokio::runtime::Runtime>,
    ponta: Option<Endpoint>,
    codigo: Option<(String, Instant)>,
    pedido: Option<Pedido>,
    con: HashMap<String, Connection>,
    barrada: Option<i64>,
    /// So estes videos podem ser pedidos: codigo e caminho.
    videos: HashMap<String, PathBuf>,
    /// Os que estao sendo diminuidos agora.
    fazendo: HashMap<String, i32>,
}

#[derive(Default)]
pub struct Celular(Mutex<Estado>);

fn igual(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (p, q)| x | (p ^ q)) == 0
}

pub fn sorteia(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("sem numeros aleatorios");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn argon() -> argon2::Argon2<'static> {
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, argon2::Params::new(19 * 1024, 2, 1, None).expect("argon2"))
}

fn embaralha(s: &str) -> R<String> {
    use argon2::password_hash::{PasswordHasher, SaltString};
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    let sal = SaltString::encode_b64(&b).map_err(|e| e.to_string())?;
    argon().hash_password(s.as_bytes(), &sal).map(|h| h.to_string()).map_err(|e| e.to_string())
}

fn confere(s: &str, h: &str) -> bool {
    use argon2::password_hash::{PasswordHash, PasswordVerifier};
    PasswordHash::new(h).is_ok_and(|h| argon().verify_password(s.as_bytes(), &h).is_ok())
}

/// A chave deste PC, guardada de um jeito que so este usuario do Windows abre.
fn chave(a: &App) -> R<SecretKey> {
    let c = a.db.lock().unwrap();
    if let Some(k) = db::setting(&c, "cel_chave").and_then(|h| (0..h.len() / 2).map(|i| u8::from_str_radix(h.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Option<Vec<u8>>>()).and_then(|b| sys::protect(&b, true)).and_then(|b| <[u8; 32]>::try_from(b).ok()) {
        return Ok(SecretKey::from_bytes(&k));
    }
    let k = SecretKey::generate();
    let g = sys::protect(&k.to_bytes(), false).ok_or("O Windows não conseguiu proteger a chave do celular.")?;
    db::set_setting(&c, "cel_chave", &g.iter().map(|x| format!("{x:02x}")).collect::<String>()).map_err(|e| e.to_string())?;
    // chave nova: os celulares antigos nao acham mais este PC
    let _ = db::set_setting(&c, "cel_ap", "[]");
    Ok(k)
}

fn aparelhos(a: &App) -> Vec<Value> {
    db::setting(&a.db.lock().unwrap(), "cel_ap").and_then(|x| serde_json::from_str(&x).ok()).unwrap_or_default()
}

fn grava_ap(a: &App, l: &[Value]) {
    let _ = db::set_setting(&a.db.lock().unwrap(), "cel_ap", &json!(l).to_string());
}

fn pode(a: &App, id: &str) -> bool {
    aparelhos(a).iter().any(|x| x["id"] == id)
}

fn viu(a: &App, id: &str, onde: Option<&str>) {
    let mut l = aparelhos(a);
    if let Some(x) = l.iter_mut().find(|x| x["id"] == id) {
        x["visto"] = json!(db::now());
        if let Some(o) = onde {
            x["onde"] = json!(o);
        }
        grava_ap(a, &l);
    }
}

fn muda(app: &AppHandle) {
    let _ = app.emit("celular", ());
}

fn nome_pc() -> String {
    std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).ok().filter(|x| !x.is_empty()).unwrap_or("Seu PC".into())
}

/* ---------- ligar e desligar ---------- */

pub fn liga(app: &AppHandle, a: &App) -> R<()> {
    let st = app.state::<Celular>();
    if st.0.lock().unwrap().rt.is_some() {
        return Ok(());
    }
    let k = chave(a)?;
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).max_blocking_threads(6).thread_name("celular").enable_all().build().map_err(|e| e.to_string())?;
    let t = QuicTransportConfig::builder().max_concurrent_bidi_streams(32u32.into()).max_concurrent_uni_streams(0u32.into()).keep_alive_interval(Duration::from_secs(15)).build();
    let ponta = rt.block_on(Endpoint::builder(presets::N0).secret_key(k).alpns(vec![fio::ALPN.to_vec()]).transport_config(t).bind()).map_err(|_| "Não consegui abrir a conexão do celular. Confira a internet.")?;
    let (e, h, b) = (ponta.clone(), app.clone(), a.clone());
    rt.spawn(async move {
        // no maximo tantos estranhos batendo na porta ao mesmo tempo
        let porta = Arc::new(tokio::sync::Semaphore::new(12));
        while let Some(q) = e.accept().await {
            let Ok(vez) = porta.clone().try_acquire_owned() else { q.refuse(); continue };
            let (h, b) = (h.clone(), b.clone());
            tokio::spawn(async move {
                let c = tokio::time::timeout(Duration::from_secs(10), async { q.accept().ok()?.await.ok() }).await.ok().flatten();
                drop(vez);
                if let Some(c) = c {
                    conversa(h, b, c).await;
                }
            });
        }
    });
    let mut g = st.0.lock().unwrap();
    g.ponta = Some(ponta);
    g.rt = Some(rt);
    Ok(())
}

pub fn desliga(app: &AppHandle) {
    let st = app.state::<Celular>();
    let mut g = st.0.lock().unwrap();
    let (rt, p) = (g.rt.take(), g.ponta.take());
    g.con.drain().for_each(|(_, c)| c.close(fio::DESLIGOU.into(), b""));
    g.codigo = None;
    g.pedido = None;
    drop(g);
    crate::leitura::limpa(true);
    if let (Some(rt), Some(p)) = (rt, p) {
        let _ = rt.block_on(tokio::time::timeout(Duration::from_secs(2), p.close()));
        rt.shutdown_background();
    }
}

fn codigo_vale(g: &Estado) -> Option<&str> {
    g.codigo.as_ref().filter(|c| c.1.elapsed() < CODIGO_VALE).map(|c| c.0.as_str())
}

/* ---------- a conversa ---------- */

async fn conversa(app: AppHandle, a: App, c: Connection) {
    let id = c.remote_id().to_string();
    let entra = {
        let st = app.state::<Celular>();
        let mut g = st.0.lock().unwrap();
        let ok = pode(&a, &id);
        if !ok && codigo_vale(&g).is_none() {
            g.barrada = Some(db::now());
            false
        } else {
            if ok {
                g.con.insert(id.clone(), c.clone());
            }
            true
        }
    };
    if !entra {
        c.close(fio::NAO_PODE.into(), b"");
        muda(&app);
        return;
    }
    viu(&a, &id, None);
    muda(&app);
    let vagas = Arc::new(tokio::sync::Semaphore::new(16));
    while let Ok((s, r)) = c.accept_bi().await {
        let Ok(v) = vagas.clone().acquire_owned().await else { break };
        let (app, a, id, c) = (app.clone(), a.clone(), id.clone(), c.clone());
        tokio::spawn(async move {
            let _v = v;
            let _ = um(app, a, id, c, s, r).await;
        });
    }
    viu(&a, &id, onde(&c));
    let st = app.state::<Celular>();
    let mut g = st.0.lock().unwrap();
    if g.con.get(&id).is_some_and(|x| x.stable_id() == c.stable_id()) {
        g.con.remove(&id);
    }
    drop(g);
    muda(&app);
}

fn onde(c: &Connection) -> Option<&'static str> {
    use tsuzuku_cel::iroh::TransportAddr;
    let l = c.paths();
    let p = l.iter().find(|p| p.is_selected()).or_else(|| l.iter().next())?;
    Some(match p.remote_addr() {
        TransportAddr::Ip(i) if em_casa(i.ip()) => "casa",
        _ => "rua",
    })
}

fn em_casa(ip: std::net::IpAddr) -> bool {
    use std::net::IpAddr::*;
    match ip {
        V4(i) => i.is_private() || i.is_loopback() || i.is_link_local(),
        V6(i) => i.is_loopback() || i.to_ipv4_mapped().is_some_and(|x| em_casa(V4(x))) || (i.segments()[0] & 0xfe00) == 0xfc00 || (i.segments()[0] & 0xffc0) == 0xfe80,
    }
}

/// O que responder: uma lista, uma imagem ou um pedaco de video.
enum Sai {
    Json(u16, Value),
    Bytes(&'static str, Vec<u8>),
    Video(std::fs::File, u64, u64, u64, bool),
}

fn erro(c: u16, t: &str) -> Sai {
    Sai::Json(c, json!({"erro": t}))
}

async fn um(app: AppHandle, a: App, id: String, c: Connection, mut s: SendStream, mut r: RecvStream) -> R<()> {
    let dentro = pode(&a, &id);
    let v = tokio::time::timeout(Duration::from_secs(10), fio::recebe(&mut r, if dentro { fio::MAX_PEDIDO } else { fio::MAX_FORA })).await.map_err(|e| e.to_string())??;
    let (m, p) = (v["m"].as_str().unwrap_or("").to_string(), v["p"].as_str().unwrap_or("").to_string());
    let (h, b, i, faixa) = (app.clone(), v["b"].clone(), id.clone(), v["r"].as_str().map(String::from));
    let a2 = a.clone();
    let sai = tokio::task::spawn_blocking(move || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if dentro { rota(&h, &a2, &i, &m, &p, &b, faixa.as_deref()) } else { porta(&h, &a2, &i, &m, &p, &b) }
        })).unwrap_or_else(|_| erro(500, "Algo falhou no PC. Tente de novo."))
    }).await.map_err(|e| e.to_string())?;
    if !dentro && pode(&a, &id) {
        // acabou de ser permitido: a mesma conversa continua, agora como de casa
        app.state::<Celular>().0.lock().unwrap().con.insert(id.clone(), c.clone());
    }
    match sai {
        Sai::Json(code, v) => {
            let b = v.to_string().into_bytes();
            fio::manda(&mut s, &json!({"s": code, "n": b.len()})).await?;
            s.write_all(&b).await.map_err(|e| e.to_string())?;
        }
        Sai::Bytes(t, b) => {
            fio::manda(&mut s, &json!({"s": 200, "t": t, "n": b.len()})).await?;
            s.write_all(&b).await.map_err(|e| e.to_string())?;
        }
        Sai::Video(mut f, de, ate, tam, parte) => {
            fio::manda(&mut s, &json!({"s": if parte { 206 } else { 200 }, "t": "video/mp4", "n": ate - de + 1, "de": de, "ate": ate, "tam": tam})).await?;
            let mut falta = ate - de + 1;
            while falta > 0 {
                let n = falta.min(256 << 10) as usize;
                let (g, b) = tokio::task::spawn_blocking(move || { let mut b = vec![0u8; n]; let ok = f.read_exact(&mut b).is_ok(); (f, ok.then_some(b)) }).await.map_err(|e| e.to_string())?;
                f = g;
                let b = b.ok_or("o arquivo mudou")?;
                s.write_all(&b).await.map_err(|e| e.to_string())?;
                falta -= n as u64;
            }
        }
    }
    let _ = s.finish();
    if !dentro && !pode(&a, &id) {
        // quem ainda nao entrou nao segura a conversa para sempre
        let acabou = {
            let st = app.state::<Celular>();
            let g = st.0.lock().unwrap();
            codigo_vale(&g).is_none() && !g.pedido.as_ref().is_some_and(|p| p.id == id)
        };
        if acabou {
            tokio::time::sleep(Duration::from_millis(500)).await;
            c.close(fio::NAO_PODE.into(), b"");
        }
    }
    Ok(())
}

/* ---------- a porta: quem ainda nao entrou ---------- */

fn trava(a: &App) -> Option<i64> {
    db::setting(&a.db.lock().unwrap(), "cel_trava").and_then(|x| x.parse().ok()).filter(|t| *t > db::now())
}

fn porta(app: &AppHandle, a: &App, id: &str, m: &str, p: &str, b: &Value) -> Sai {
    let st = app.state::<Celular>();
    if (m, p) == ("GET", "/espera") {
        let mut g = st.0.lock().unwrap();
        let Some(q) = g.pedido.as_ref().filter(|q| q.id == id) else { return Sai::Json(200, json!({"r": false})) };
        let r = q.ok.or((q.quando.elapsed() > PEDIDO_VALE).then_some(false));
        if r.is_some() {
            g.pedido = None;
            drop(g);
            muda(app);
        }
        return Sai::Json(200, json!({"r": r}));
    }
    if !matches!((m, p), ("POST", "/ola" | "/entrar")) {
        return Sai::Json(401, json!({"erro": "Este celular não pode entrar. Leia o código do PC de novo.", "barrado": true}));
    }
    // sem o codigo da tela do PC, nada mais responde
    if !codigo_vale(&st.0.lock().unwrap()).is_some_and(|c| igual(c, b["c"].as_str().unwrap_or(""))) {
        return erro(403, "Esse código já venceu. Abra Ajustes, Celular, no PC para ver o novo.");
    }
    match (m, p) {
        ("POST", "/ola") => Sai::Json(200, json!({"nome": nome_pc()})),
        ("POST", "/entrar") => {
            if let Some(t) = trava(a) {
                return erro(429, &format!("Muitas senhas erradas. Espere {} min e tente de novo.", (t - db::now() + 59) / 60));
            }
            // uma senha de cada vez: tentar varias juntas nao ajuda
            static VEZ: Mutex<()> = Mutex::new(());
            let _v = VEZ.lock().unwrap_or_else(|e| e.into_inner());
            if trava(a).is_some() {
                return erro(429, "Muitas senhas erradas. Espere um pouco e tente de novo.");
            }
            let (u, h) = { let c = a.db.lock().unwrap(); (db::setting(&c, "cel_user").unwrap_or_default(), db::setting(&c, "cel_senha").unwrap_or_default()) };
            let s = b["senha"].as_str().unwrap_or("");
            let certo = confere(s, &h) & igual(&u.to_lowercase(), &b["usuario"].as_str().unwrap_or("").trim().to_lowercase());
            let c = a.db.lock().unwrap();
            if !certo || h.is_empty() {
                let n = db::setting(&c, "cel_erros").and_then(|x| x.parse::<i64>().ok()).unwrap_or(0) + 1;
                let trancou = n >= ERROS;
                let _ = db::set_setting(&c, "cel_erros", &if trancou { 0 } else { n }.to_string());
                if trancou {
                    let _ = db::set_setting(&c, "cel_trava", &(db::now() + TRAVA).to_string());
                }
                drop(c);
                st.0.lock().unwrap().barrada = Some(db::now());
                muda(app);
                if trancou {
                    sys::toast("Alguém errou a senha do celular 5 vezes", "O acesso pelo celular ficou travado por 15 minutos.");
                }
                return erro(if trancou { 429 } else { 401 }, &if trancou { "Muitas senhas erradas. Espere 15 min e tente de novo.".into() } else { format!("Usuário ou senha errados. {} {}.", if ERROS - n == 1 { "Falta" } else { "Faltam" }, if ERROS - n == 1 { "1 tentativa".into() } else { format!("{} tentativas", ERROS - n) }) });
            }
            let _ = db::set_setting(&c, "cel_erros", "0");
            drop(c);
            let nome: String = b["nome"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(40).collect();
            let mut n = [0u8; 4];
            let _ = getrandom::fill(&mut n);
            let n = u32::from_be_bytes(n) % 10_000;
            let numero = format!("{:02} {:02}", n / 100, n % 100);
            {
                let mut g = st.0.lock().unwrap();
                if g.pedido.as_ref().is_some_and(|p| p.id != id && p.ok.is_none() && p.quando.elapsed() < PEDIDO_VALE) {
                    return erro(409, "Outro celular está esperando a resposta no PC.");
                }
                g.pedido = Some(Pedido { id: id.into(), nome: if nome.trim().is_empty() { "Celular".into() } else { nome.trim().into() }, numero: numero.clone(), ok: None, quando: Instant::now() });
            }
            muda(app);
            sys::toast_botao("Um celular quer entrar no Tsuzuku", &format!("Abra e confira se o número é {numero}. Se não foi você, recuse."), "celular", Some(("Ver", "celular")));
            Sai::Json(200, json!({"numero": numero}))
        }
        _ => erro(404, "Não existe."),
    }
}

/* ---------- quem ja entrou ---------- */

/// As imagens guardadas no banco viram enderecos curtos, que o celular pede uma vez e guarda.
fn img(v: &mut Value) {
    imagens::leve(v);
    fn troca(v: &mut Value) {
        match v {
            Value::Array(l) => l.iter_mut().for_each(troca),
            Value::Object(o) => o.values_mut().for_each(troca),
            Value::String(s) => if let Some(h) = imagens::curto(s) { *s = format!("pc/img/{h}") },
            _ => {}
        }
    }
    troca(v);
}

pub fn codigo(p: &str) -> String {
    update::sha(p.as_bytes())[..20].to_string()
}

fn lista_clipes(app: &AppHandle, a: &App) -> (Vec<Value>, Vec<Value>) {
    let v = crate::videos_dir(app);
    let f = local::fontes(&a.db.lock().unwrap(), v.clone());
    let mut l = local::clipes(&f, v);
    let js = app.state::<Arc<lp::Lol>>().pega().map(|x| x.jogos()).unwrap_or_default();
    let c = a.db.lock().unwrap();
    local::por_jogo(&c, &mut l, &crate::mapa(&c, "clip_alias"), &crate::mapa(&c, "clip_mover"));
    local::com_nome(&c, &mut l);
    let m = partidas::mortes(&c, &js);
    drop(c);
    partidas::liga(&mut l, &js);
    let st = app.state::<Celular>();
    let mut g = st.0.lock().unwrap();
    let mut anda = |x: &Value| { let p = x["path"].as_str().unwrap_or(""); let k = codigo(p); g.videos.insert(k.clone(), p.into()); k };
    // o caminho do arquivo nao sai do PC
    let l = l.iter().map(|x| json!({"id": anda(x), "nome": x["titulo"].as_str().filter(|t| !t.is_empty()).or(x["nome"].as_str()), "jogo": x["jogo"], "ts": x["ts"], "tam": x["tam"], "seg": x["seg"], "fav": x["fav"], "tipo": x["tipo"], "partida": x["partida"], "jt": x["jt"], "fonte": x["fonte"]})).collect();
    let m = m.iter().map(|x| json!({"id": anda(x), "champ": x["champ"], "t": x["t"], "ini": x["ini"], "partida": x["partida"], "tam": x["tam"]})).collect();
    (l, m)
}

fn acha(app: &AppHandle, a: &App, k: &str) -> Option<PathBuf> {
    let st = app.state::<Celular>();
    let tem = || st.0.lock().unwrap().videos.get(k).cloned();
    tem().or_else(|| { lista_clipes(app, a); tem() }).filter(|p| p.is_file())
}

/// O tamanho menor, para a rua. Fica guardado ate a limpeza.
fn menor(a: &App, k: &str, leve: bool) -> PathBuf {
    a.dir.join("celular").join(format!("{k}{}.mp4", if leve { "-leve" } else { "" }))
}

/// Faz o menor em segundo plano. Durante a partida nao faz: o celular recebe o original.
fn prepara(app: &AppHandle, a: &App, k: &str, leve: bool) -> Value {
    let Some(p) = acha(app, a, k) else { return json!({"sem": true}) };
    let alvo = menor(a, k, leve);
    if alvo.is_file() {
        return json!({"pronto": true});
    }
    let k = &format!("{k}{}", if leve { "-leve" } else { "" });
    let st = app.state::<Celular>();
    let mut g = st.0.lock().unwrap();
    match g.fazendo.get(k.as_str()) {
        Some(-1) => return json!({"sem": true}),
        Some(n) => return json!({"pct": n}),
        None => {}
    }
    if local::EM_JOGO.load(Ordering::SeqCst) {
        return json!({"sem": true});
    }
    // um de cada vez: quem chega depois espera
    if g.fazendo.values().any(|x| *x >= 0) {
        return json!({"pct": 0});
    }
    let Some(mpv) = player::mpv(a) else { return json!({"sem": true}) };
    g.fazendo.insert(k.clone(), 0);
    drop(g);
    let (h, a, k) = (app.clone(), a.clone(), k.to_string());
    std::thread::spawn(move || {
        sys::devagar();
        let poe = |n: i32| { h.state::<Celular>().0.lock().unwrap().fazendo.insert(k.clone(), n); };
        let r = corte::para_celular(&a, &mpv, &p, &alvo, leve, &AtomicBool::new(false), &|x| poe(x.clamp(0, 99)));
        // nao valeu a pena ou nao deu: nao tenta de novo ate reabrir o app
        if r.is_ok() { h.state::<Celular>().0.lock().unwrap().fazendo.remove(&k); } else { poe(-1); }
    });
    json!({"pct": 0})
}

/// Tira os menores que ninguem ve ha 30 dias.
pub fn limpa(a: &App) {
    let Ok(d) = std::fs::read_dir(a.dir.join("celular")) else { return };
    for e in d.flatten() {
        if e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > Duration::from_secs(30 * 86400)) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// O pedaco pedido de um arquivo (primeiro e ultimo byte).
pub fn trecho(faixa: &str, tam: u64) -> Option<(u64, u64)> {
    let (a, b) = faixa.strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    let (de, ate) = match (a.parse::<u64>(), b.parse::<u64>()) {
        (Ok(a), Ok(b)) => (a, b),
        (Ok(a), _) if b.is_empty() => (a, tam.checked_sub(1)?),
        (_, Ok(n)) if a.is_empty() => (tam.saturating_sub(n), tam.checked_sub(1)?),
        _ => return None,
    };
    (de < tam && ate >= de).then(|| (de, ate.min(tam - 1)))
}

fn video(p: &Path, faixa: Option<&str>) -> Sai {
    let Ok(mut f) = std::fs::File::open(p) else { return erro(404, "Esse clipe não está mais no PC.") };
    let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
    let (de, ate) = match faixa.map(|x| trecho(x, tam)) {
        Some(Some(x)) => x,
        Some(None) => return erro(416, "Pedaço inválido."),
        None if tam > 0 => (0, tam - 1),
        None => return erro(404, "Esse clipe está vazio."),
    };
    if f.seek(SeekFrom::Start(de)).is_err() {
        return erro(404, "Esse clipe não está mais no PC.");
    }
    Sai::Video(f, de, ate, tam, faixa.is_some())
}

fn estante(a: &App) -> R<Vec<Value>> {
    db::rows(&a.db.lock().unwrap(), "SELECT i.id, i.kind, i.title, i.nome_pt, i.status, i.autor, i.season, i.progress, i.total, i.seasons, i.latest, i.latest_s, i.link, i.score, COALESCE(i.cover, i.icon) AS cover, i.updated, i.source, i.source_id,
        (COALESCE(i.local,'')<>'' OR EXISTS(SELECT 1 FROM achados h WHERE h.item=i.id)) AS pc,
        (SELECT COALESCE(SUM(seconds),0) FROM sessions x WHERE x.item=i.id)+i.base AS played,
        (SELECT MIN(at) FROM schedule h WHERE h.item=i.id AND h.at>unixepoch()) AS next_at FROM items i ORDER BY i.updated DESC", &[]).map_err(|e| e.to_string())
}

fn inteiro(p: &str) -> i64 {
    p.parse().unwrap_or(0)
}

fn figura(r: Option<(Vec<u8>, &'static str)>) -> Sai {
    r.map(|(b, t)| Sai::Bytes(t, b)).unwrap_or_else(|| erro(404, "Essa página não abriu."))
}

fn rota(app: &AppHandle, a: &App, id: &str, m: &str, alvo: &str, b: &Value, faixa: Option<&str>) -> Sai {
    let (p, q) = alvo.split_once('?').unwrap_or((alvo, ""));
    let arg = |k: &str| q.split('&').find_map(|x| x.split_once('=').filter(|x| x.0 == k).map(|x| x.1)).unwrap_or("");
    let da = |r: R<Value>| match r { Ok(mut v) => { img(&mut v); Sai::Json(200, v) } Err(e) => erro(400, &e) };
    let lol = || app.state::<Arc<lp::Lol>>().pega();
    let partes: Vec<&str> = p.trim_start_matches('/').split('/').collect();
    match (m, partes.as_slice()) {
        ("GET", ["inicio"]) => da(estante(a).map(|l| {
            let c = a.db.lock().unwrap();
            let s = |k: &str| db::setting(&c, k).unwrap_or_default();
            json!({"itens": l, "visual": s("visual"), "escuro": s("tema") != "papel", "nome": nome_pc(), "versao": update::version(), "lol": lol().is_some()})
        })),
        ("GET", ["clipes"]) => { let (l, m) = lista_clipes(app, a); da(Ok(json!({"clipes": l, "mortes": m}))) }
        ("GET", ["mini", k]) => {
            let mpv = if local::EM_JOGO.load(Ordering::SeqCst) { None } else { player::mpv(a) };
            let v = acha(app, a, k).map(|p| local::miniatura(&a.dir, &p.display().to_string(), mpv)).unwrap_or_default();
            v["img"].as_str().and_then(imagens::bytes).map(|(b, t)| Sai::Bytes(if t.contains("png") { "image/png" } else { "image/jpeg" }, b)).unwrap_or_else(|| erro(404, "Sem imagem ainda."))
        }
        ("GET", ["prepara", k]) => Sai::Json(200, prepara(app, a, k, arg("q") == "leve")),
        ("GET", ["video", k]) => {
            let Some(p) = acha(app, a, k) else { return erro(404, "Esse clipe não está mais no PC.") };
            let q = arg("q");
            let n = menor(a, k, q == "leve");
            video(if (q == "menor" || q == "leve") && n.is_file() { &n } else { &p }, faixa)
        }
        ("POST", ["estrela", k]) => {
            let Some(p) = acha(app, a, k) else { return erro(404, "Esse clipe não está mais no PC.") };
            let r = crate::marca_clipes(a, &[p.display().to_string()], Some(b["fav"] == true), None);
            let _ = app.emit("changed", ());
            da(r.map(|_| json!({})))
        }
        ("GET", ["img", h]) => {
            let pega = || imagens::pega(h);
            let r = pega().or_else(|| { let _ = estante(a).map(|l| img(&mut json!(l))); pega() });
            r.map(|(b, t)| Sai::Bytes(if t.contains("png") { "image/png" } else if t.contains("webp") { "image/webp" } else { "image/jpeg" }, b)).unwrap_or_else(|| erro(404, "Sem imagem."))
        }
        ("GET", ["obra", i]) => da((|| {
            let i = inteiro(i);
            let n = db::rows(&a.db.lock().unwrap(), "SELECT temp, num, nota FROM notas WHERE item=?1 ORDER BY temp, num", &[&i]).map_err(|e| e.to_string())?;
            Ok(json!({"notas": n}))
        })()),
        // ler o que esta no PC
        ("GET", ["caps", i]) => da(crate::leitura::lista(a, inteiro(i))),
        ("GET", ["cap", k]) => da(crate::leitura::abre(a, k)),
        ("GET", ["pag", k, n]) => figura(n.parse().ok().and_then(|n| crate::leitura::pagina(a, k, n, arg("q")))),
        ("GET", ["parte", k, n]) => da(crate::leitura::parte(a, k, n.parse().unwrap_or(0))),
        ("GET", ["fig", k, n]) => figura(n.parse().ok().and_then(|n| crate::leitura::figura(a, k, n, &crate::livro::pct(arg("h")), arg("q")))),
        ("POST", ["link", k, n]) => da(Ok(crate::leitura::destino(a, k, n.parse().unwrap_or(0), b["h"].as_str().unwrap_or("")))),
        ("POST", ["leu", k]) => {
            let r = crate::leitura::leu(a, k, b);
            if r.as_ref().is_ok_and(|v| !v["marca"].is_null()) { let _ = app.emit("changed", ()); }
            da(r)
        }
        ("GET", ["arte", i]) => da(obras::arte(&a.db, inteiro(i)).map(|u| json!({"u": u}))),
        ("POST", ["passo", i]) => {
            let i = inteiro(i);
            let c = a.db.lock().unwrap();
            let l = db::rows(&c, "SELECT * FROM items WHERE id=?1", &[&i]).unwrap_or_default();
            let Some(x) = l.first().filter(|x| x["kind"] != "jogo") else { return erro(404, "Essa obra saiu da estante.") };
            let Some((s, n, am, st)) = db::next(x, if b["d"] == -1 { -1.0 } else { 1.0 }) else { return erro(409, if b["d"] == -1 { "Você ainda não começou." } else { "Esse já é o último." }) };
            if let Err(e) = db::bump(&c, i, s, n, am, &st) { return erro(500, &e) }
            crate::mal::enqueue(&c, i);
            drop(c);
            let _ = app.emit("changed", ());
            Sai::Json(200, json!({"season": s, "progress": n, "status": st}))
        }
        ("POST", ["nota", i]) => {
            let n = b["nota"].as_f64();
            if n.is_some_and(|n| !(0.0..=10.0).contains(&n)) { return erro(400, "A nota vai de 0 a 10.") }
            let i = inteiro(i);
            if b["num"].is_number() {
                return da(crate::nota_da(app.clone(), app.state(), i, b["temp"].as_i64().unwrap_or(1), b["num"].as_f64().unwrap_or(0.0), n).map(|_| json!({})));
            }
            let c = a.db.lock().unwrap();
            let r = db::save_item(&c, &json!({"id": i, "score": n}));
            if r.is_ok() { crate::mal::enqueue(&c, i); }
            drop(c);
            let _ = app.emit("changed", ());
            da(r.map(|_| json!({})))
        }
        ("POST", ["busca"]) => {
            let (k, t) = (b["kind"].as_str().unwrap_or(""), b["q"].as_str().unwrap_or("").trim());
            if !["anime", "serie", "filme", "manga", "novel", "ler", "jogo"].contains(&k) || t.is_empty() || t.len() > 100 { return erro(400, "Escreva o nome.") }
            da(crate::api::search(k, t).map(|l| json!(l)))
        }
        ("POST", ["poe"]) => {
            // so os campos que a busca devolve, e sempre como obra nova
            let mut n = serde_json::Map::new();
            for k in ["kind", "title", "source", "source_id", "cover", "total", "genres", "minutes", "link", "seasons", "latest", "latest_s", "nome_pt", "year", "autor", "alt", "mal_id"] {
                if let Some(x) = b.get(k).filter(|x| !x.is_null()) { n.insert(k.into(), x.clone()); }
            }
            if !n.get("cover").is_none_or(|c| c.as_str().is_some_and(|c| c.starts_with("https://"))) { n.remove("cover"); }
            if n.get("link").is_some_and(|c| !c.as_str().is_some_and(|c| c.starts_with("https://"))) { n.remove("link"); }
            n.insert("status".into(), json!("quero"));
            da(crate::save_item(app.clone(), app.state(), Value::Object(n)).map(|i| { let _ = app.emit("changed", ()); json!({"id": i}) }))
        }
        ("GET", ["jogos"]) => da((|| {
            let c = a.db.lock().unwrap();
            let e = |x: rusqlite::Error| x.to_string();
            // os ultimos 7 dias, terminando hoje
            let dias = db::rows(&c, "WITH RECURSIVE d(n) AS (SELECT 6 UNION ALL SELECT n-1 FROM d WHERE n>0) SELECT date('now','localtime','-'||n||' days') AS dia, CAST(strftime('%w','now','localtime','-'||n||' days') AS INTEGER) AS sem, (SELECT COALESCE(SUM(seconds),0) FROM sessions WHERE date(ts,'unixepoch','localtime')=date('now','localtime','-'||n||' days')) AS seg FROM d", &[]).map_err(e)?;
            let jogos = db::rows(&c, "SELECT i.id, i.title, COALESCE(i.cover,i.icon) AS cover, (SELECT COALESCE(SUM(seconds),0) FROM sessions x WHERE x.item=i.id)+i.base AS total,
                (SELECT COALESCE(SUM(seconds),0) FROM sessions x WHERE x.item=i.id AND x.ts>=unixepoch('now','-7 days')) AS semana, (SELECT MAX(ts+seconds) FROM sessions x WHERE x.item=i.id) AS ultima
                FROM items i WHERE i.kind='jogo' ORDER BY semana DESC, COALESCE(ultima,0) DESC, total DESC", &[]).map_err(e)?;
            Ok(json!({"dias": dias, "jogos": jogos}))
        })()),
        ("GET", ["jogo", i]) => da(db::jogo(&a.db.lock().unwrap(), inteiro(i)).map_err(|e| e.to_string())),
        ("GET", ["musicas"]) => {
            let d = match arg("p") { "mes" => 30, "ano" => 365, _ => 7 };
            da(db::top_music(&a.db.lock().unwrap(), db::now() - d * 86400, db::now() + 60, 30).map_err(|e| e.to_string()))
        }
        ("GET", ["lol"]) => {
            let Some(l) = lol() else { return Sai::Json(200, json!({"partidas": []})) };
            let v: Value = serde_json::from_slice(&lp::server::pede(&l, "matches", None).1).unwrap_or_default();
            // a chave da Riot e os outros jogadores ficam no PC
            let ms: Vec<Value> = v["matches"].as_array().map(|m| m.iter().take(100).map(|r| json!({"id": r["id"], "ts": r["when"], "dur": r["dur"], "fila": r["queue"], "champ": r["champ"], "opp": r["opp"], "win": r["win"], "k": r["k"], "d": r["d"], "a": r["a"], "cs": r["cs"], "role": r["role"]})).collect()).unwrap_or_default();
            da(Ok(json!({"partidas": ms, "nomes": lp::server::nomes(&l), "elo": v["pdl"].as_array().and_then(|p| p.last()).cloned()})))
        }
        ("GET", ["partida", k]) => {
            let ok = k.len() < 40 && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            let Some(l) = lol().filter(|_| ok) else { return erro(404, "Partida não encontrada.") };
            let (c, b) = lp::server::pede(&l, &format!("summary?id={k}"), None);
            let v: Value = serde_json::from_slice(&b).unwrap_or_default();
            if c != 200 { return erro(404, "Partida não encontrada.") }
            let r = &v["match"];
            da(Ok(json!({"r": {"champ": r["champ"], "opp": r["opp"], "win": r["win"], "k": r["k"], "d": r["d"], "a": r["a"], "dur": r["dur"], "ts": r["when"], "items": r["items"], "role": r["role"], "deaths": r["deaths"]}, "resumo": v["summary"], "linhas": v["rows"]})))
        }
        ("GET", ["lolimg", resto @ ..]) => {
            // so os icones oficiais, que o app ja tem guardados
            let c = resto.join("/");
            if c.contains("..") || c.len() > 120 { return erro(404, "Sem imagem.") }
            lol().and_then(|l| lp::server::imagem(&l, &format!("/{c}"))).map(|(b, t)| Sai::Bytes(t, b)).unwrap_or_else(|| erro(404, "Sem imagem."))
        }
        ("GET", ["espera"]) => {
            // a pessoa acabou de clicar em Permitir
            let mut g = app.state::<Celular>().inner().0.lock().unwrap();
            if g.pedido.as_ref().is_some_and(|x| x.id == id) { g.pedido = None; }
            Sai::Json(200, json!({"r": true}))
        }
        ("POST", ["sair"]) => { tira(app, a, id, false); Sai::Json(200, json!({})) }
        _ => erro(404, "Isso não existe no PC. Atualize o app do celular."),
    }
}

/* ---------- a tela no PC ---------- */

fn tira(app: &AppHandle, a: &App, id: &str, fecha: bool) {
    let l: Vec<Value> = aparelhos(a).into_iter().filter(|x| x["id"] != id).collect();
    grava_ap(a, &l);
    let c = app.state::<Celular>().0.lock().unwrap().con.remove(id);
    if let Some(c) = c.filter(|_| fecha) {
        c.close(fio::NAO_PODE.into(), b"");
    }
    muda(app);
}

fn escapa(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

#[tauri::command]
pub async fn cel_ver(app: AppHandle, codigo: bool) -> R<Value> {
    crate::bg(move || {
        let a = app.state::<App>().inner().clone();
        let st = app.state::<Celular>();
        let (on, user, tem) = { let c = a.db.lock().unwrap(); (db::setting(&c, "cel").as_deref() == Some("1"), db::setting(&c, "cel_user"), db::setting(&c, "cel_senha").is_some()) };
        let mut g = st.0.lock().unwrap();
        let dentro: Vec<String> = g.con.keys().cloned().collect();
        let ap: Vec<Value> = aparelhos(&a).into_iter().map(|mut x| {
            let c = x["id"].as_str().and_then(|i| g.con.get(i));
            x["aberto"] = json!(dentro.iter().any(|d| x["id"] == json!(d)));
            if let Some(o) = c.and_then(onde) { x["onde"] = json!(o); }
            x
        }).collect();
        let pedido = g.pedido.as_ref().filter(|p| p.ok.is_none() && p.quando.elapsed() < PEDIDO_VALE).map(|p| json!({"nome": p.nome, "numero": p.numero}));
        let mut qr = Value::Null;
        if let (true, true, true, Some(p)) = (codigo, on, tem, g.ponta.clone()) {
            // o codigo vale 5 minutos e so existe enquanto esta tela estiver aberta
            if g.codigo.as_ref().is_none_or(|c| c.1.elapsed() > CODIGO_VALE - Duration::from_secs(20)) {
                g.codigo = Some((sorteia(16), Instant::now()));
            }
            let c = g.codigo.as_ref().map(|c| c.0.clone()).unwrap_or_default();
            let e = p.addr();
            let ips: Vec<String> = e.ip_addrs().take(6).map(|x| x.to_string()).collect();
            let mut u = format!("tsuzuku://parear?k={}&c={c}&n={}&a={}", p.id(), escapa(&nome_pc()), escapa(&ips.join(",")));
            if let Some(r) = e.relay_urls().next() { u += &format!("&r={}", escapa(r.as_str())); }
            let svg = qrcode::QrCode::with_error_correction_level(u.as_bytes(), qrcode::EcLevel::L).map_err(|e| e.to_string())?.render::<qrcode::render::svg::Color>().min_dimensions(300, 300).build();
            qr = json!({"svg": svg, "link": u, "internet": e.relay_urls().next().is_some()});
        }
        Ok(json!({"on": on, "ligado": g.rt.is_some(), "user": user, "senha": tem, "aparelhos": ap, "pedido": pedido, "barrada": g.barrada, "trava": trava(&a), "qr": qr}))
    }).await
}

#[tauri::command]
pub async fn cel_liga(app: AppHandle, on: bool) -> R<()> {
    crate::bg(move || {
        let a = app.state::<App>().inner().clone();
        if on {
            if db::setting(&a.db.lock().unwrap(), "cel_senha").is_none() { return Err("Crie o usuário e a senha primeiro.".into()) }
            liga(&app, &a)?;
        } else {
            desliga(&app);
        }
        let r = db::set_setting(&a.db.lock().unwrap(), "cel", if on { "1" } else { "0" }).map_err(|e| e.to_string());
        r
    }).await
}

/// Fechou a tela do codigo: ele deixa de valer na hora, a nao ser que ja tenha alguem esperando.
#[tauri::command]
pub fn cel_fecha(app: AppHandle) {
    app.state::<Celular>().0.lock().unwrap().codigo = None;
}

#[tauri::command]
pub async fn cel_conta(app: AppHandle, user: String, senha: String) -> R<()> {
    crate::bg(move || {
        let a = app.state::<App>().inner().clone();
        let u = user.trim();
        if u.chars().count() < 3 || u.chars().count() > 30 { return Err("O usuário precisa ter de 3 a 30 letras.".into()) }
        if senha.chars().count() < 8 { return Err("A senha precisa ter pelo menos 8 letras ou números.".into()) }
        if senha.len() > 200 { return Err("Essa senha é longa demais.".into()) }
        let s = senha.to_lowercase();
        if s.contains(&u.to_lowercase()) || s.chars().all(|c| Some(c) == s.chars().next()) || ["12345678", "123456789", "1234567890", "senha123", "password", "qwertyui", "87654321", "tsuzuku1"].contains(&s.as_str()) {
            return Err("Essa senha é fácil de adivinhar. Escolha outra.".into());
        }
        let h = embaralha(&senha)?;
        {
            let c = a.db.lock().unwrap();
            for (k, v) in [("cel_user", u), ("cel_senha", h.as_str()), ("cel_erros", "0"), ("cel_trava", "0")] {
                db::set_setting(&c, k, v).map_err(|e| e.to_string())?;
            }
        }
        // senha nova: todos os celulares entram de novo
        for x in aparelhos(&a) { tira(&app, &a, x["id"].as_str().unwrap_or(""), true); }
        Ok(())
    }).await
}

#[tauri::command]
pub async fn cel_tira(app: AppHandle, id: String) -> R<()> {
    crate::bg(move || { let a = app.state::<App>().inner().clone(); tira(&app, &a, &id, true); Ok(()) }).await
}

#[tauri::command]
pub async fn cel_responde(app: AppHandle, numero: String, sim: bool) -> R<()> {
    crate::bg(move || {
        let a = app.state::<App>().inner().clone();
        let st = app.state::<Celular>();
        let mut g = st.0.lock().unwrap();
        let p = g.pedido.as_mut().filter(|p| p.ok.is_none() && p.numero == numero && p.quando.elapsed() < PEDIDO_VALE).ok_or("Esse pedido já venceu.")?;
        p.ok = Some(sim);
        let (id, nome) = (p.id.clone(), p.nome.clone());
        if sim {
            // o codigo serve para um celular so
            g.codigo = None;
            let mut l = aparelhos(&a);
            l.retain(|x| x["id"] != json!(id));
            l.push(json!({"id": id, "nome": nome, "desde": db::now(), "visto": db::now()}));
            grava_ap(&a, &l);
        }
        drop(g);
        muda(&app);
        Ok(())
    }).await
}

/// O codigo que leva o celular ao download do app.
#[tauri::command]
pub fn cel_app() -> R<String> {
    let u = "https://github.com/KrulTepesk/tsuzuku/releases/latest/download/Tsuzuku.apk";
    Ok(qrcode::QrCode::with_error_correction_level(u.as_bytes(), qrcode::EcLevel::M).map_err(|e| e.to_string())?.render::<qrcode::render::svg::Color>().min_dimensions(240, 240).build())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn senha() {
        let h = embaralha("abacaxi-roxo").unwrap();
        assert!(h.starts_with("$argon2id$") && !h.contains("abacaxi"));
        assert!(confere("abacaxi-roxo", &h) && !confere("abacaxi-rox", &h) && !confere("", &h) && !confere("x", ""));
        assert_ne!(h, embaralha("abacaxi-roxo").unwrap());
    }
    #[test]
    fn pedacos() {
        assert_eq!(trecho("bytes=0-", 100), Some((0, 99)));
        assert_eq!(trecho("bytes=10-19", 100), Some((10, 19)));
        assert_eq!(trecho("bytes=90-500", 100), Some((90, 99)));
        assert_eq!(trecho("bytes=-10", 100), Some((90, 99)));
        for r in ["bytes=100-", "bytes=9-3", "bytes=a-b", "0-1", "bytes=-", ""] { assert_eq!(trecho(r, 100), None, "{r}"); }
        assert_eq!(trecho("bytes=0-", 0), None);
    }
    #[test]
    fn igualdade() {
        assert!(igual("abc", "abc") && !igual("abc", "abd") && !igual("abc", "ab"));
        assert_eq!(escapa("PC do Krul"), "PC%20do%20Krul");
    }
}
