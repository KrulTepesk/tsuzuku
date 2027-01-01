//! O pequeno servidor que so a tela do proprio app usa. Fica em 127.0.0.1 e todo endereco comeca com o segredo da vez.
use crate::cliente::{sha, Cel, BARRADO, FORA, R};
use include_dir::{include_dir, Dir};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

static TELA: Dir = include_dir!("$CARGO_MANIFEST_DIR/../ui");
// as letras e as imagens dos visuais sao as mesmas do PC
static LETRAS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../ui/f");
static VISUAIS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../ui/v");
// o mesmo filtro do leitor de novels do PC
static LIMPA: &[u8] = include_bytes!("../../../ui/novellimpa.js");
static ICONE: &[u8] = include_bytes!("../../../ui/icone.png");

fn arquivo(p: &str) -> Option<&'static [u8]> {
    match p {
        "icone.png" => return Some(ICONE),
        "novellimpa.js" => return Some(LIMPA),
        _ => {}
    }
    match p.split_once('/') {
        Some(("f", x)) => LETRAS.get_file(x),
        Some(("v", x)) if !x.contains('/') => VISUAIS.get_file(x),
        _ => TELA.get_file(p),
    }.map(|f| f.contents())
}

/// Desfaz os %XX de um endereco.
pub fn abre(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(x)) => { o.push(x); i += 3; }
            (c, _) => { o.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&o).into_owned()
}

pub async fn atende(cel: Arc<Cel>, porta: u16) -> R<String> {
    let l = TcpListener::bind(("127.0.0.1", porta)).await.map_err(|e| e.to_string())?;
    let casa = format!("127.0.0.1:{}", l.local_addr().map_err(|e| e.to_string())?.port());
    let url = format!("http://{casa}/{}/", cel.segredo);
    tokio::spawn(async move {
        loop {
            let Ok((s, _)) = l.accept().await else { tokio::time::sleep(Duration::from_millis(50)).await; continue };
            let (cel, casa) = (cel.clone(), casa.clone());
            tokio::spawn(async move { let _ = um(cel, &casa, s).await; });
        }
    });
    Ok(url)
}

struct Pedido { m: String, p: String, faixa: Option<String>, corpo: Value }

async fn le(s: &mut TcpStream, casa: &str, segredo: &str) -> Option<Pedido> {
    let mut b = Vec::with_capacity(4096);
    loop {
        if b.len() > 32 << 10 || s.read_buf(&mut b).await.ok()? == 0 { return None; }
        let mut hs = [httparse::EMPTY_HEADER; 64];
        let mut r = httparse::Request::new(&mut hs);
        let httparse::Status::Complete(n) = r.parse(&b).ok()? else { continue };
        let h = |k: &str| r.headers.iter().find(|h| h.name.eq_ignore_ascii_case(k)).and_then(|h| std::str::from_utf8(h.value).ok()).map(String::from);
        let (m, p, faixa) = (r.method?.to_string(), r.path?.to_string(), h("range"));
        // outro app do celular, ou um site, nao passa daqui
        if h("host").as_deref() != Some(casa) { return None; }
        let p = p.strip_prefix('/')?.strip_prefix(segredo)?.strip_prefix('/')?.to_string();
        if h("origin").is_some_and(|o| o != format!("http://{casa}")) { return None; }
        let t: usize = h("content-length").and_then(|x| x.parse().ok()).unwrap_or(0);
        if t > 64 << 10 { return None; }
        let mut c = b[n..].to_vec();
        while c.len() < t { if s.read_buf(&mut c).await.ok()? == 0 { return None; } }
        return Some(Pedido { m, p, faixa, corpo: serde_json::from_slice(&c).unwrap_or_default() });
    }
}

async fn cab(s: &mut TcpStream, code: u64, tipo: &str, n: u64, mais: &str) -> std::io::Result<()> {
    let csp = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data:; media-src 'self' blob:; font-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'";
    s.write_all(format!("HTTP/1.1 {code} x\r\nContent-Type: {tipo}\r\nContent-Length: {n}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {csp}\r\n{mais}\r\n").as_bytes()).await
}

async fn da(s: &mut TcpStream, code: u64, v: &Value) -> std::io::Result<()> {
    let b = v.to_string();
    cab(s, code, "application/json; charset=utf-8", b.len() as u64, "Cache-Control: no-store\r\n").await?;
    s.write_all(b.as_bytes()).await
}

fn tipo(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8", "js" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8",
        "png" => "image/png", "jpg" => "image/jpeg", "woff2" => "font/woff2", "ttf" => "font/ttf", "svg" => "image/svg+xml", _ => "application/octet-stream",
    }
}

fn falha(e: &str) -> (u64, Value) {
    match e {
        FORA => (503, json!({"erro": "Não achei o seu PC. Veja se ele está ligado, com o Tsuzuku aberto.", "fora": true})),
        BARRADO => (401, json!({"erro": "Este celular não pode mais entrar. Leia o código do PC de novo.", "barrado": true})),
        e => (400, json!({"erro": e})),
    }
}

async fn um(cel: Arc<Cel>, casa: &str, mut s: TcpStream) -> std::io::Result<()> {
    let Ok(Some(q)) = tokio::time::timeout(Duration::from_secs(20), le(&mut s, casa, &cel.segredo)).await else {
        cab(&mut s, 403, "text/plain", 0, "").await?;
        return Ok(());
    };
    let limpo = q.p.split(['?', '#']).next().unwrap_or("").to_string();
    if let Some(p) = q.p.strip_prefix("l/") {
        return local(cel, &mut s, &q, p.split('?').next().unwrap_or("")).await;
    }
    if let Some(p) = q.p.strip_prefix("g/") {
        // o que ficou guardado da ultima vez, para abrir na hora
        let b = std::fs::read(cel.cfg.cache.join("guarda").join(sha(p.as_bytes()))).unwrap_or_else(|_| b"null".to_vec());
        cab(&mut s, 200, "application/json; charset=utf-8", b.len() as u64, "Cache-Control: no-store\r\n").await?;
        return s.write_all(&b).await;
    }
    if let Some(p) = q.p.strip_prefix("pc/") {
        return pc(cel, &mut s, &q, p).await;
    }
    let p = if limpo.is_empty() { "index.html" } else { &limpo };
    match arquivo(p) {
        Some(b) if q.m == "GET" => {
            let guarda = p.ends_with(".woff2") || p.ends_with(".jpg") || p.ends_with(".ttf");
            cab(&mut s, 200, tipo(p), b.len() as u64, if guarda { "Cache-Control: max-age=86400\r\n" } else { "Cache-Control: no-store\r\n" }).await?;
            s.write_all(b).await
        }
        _ => cab(&mut s, 404, "text/plain", 0, "").await,
    }
}

async fn local(cel: Arc<Cel>, s: &mut TcpStream, q: &Pedido, p: &str) -> std::io::Result<()> {
    let r: R<(u16, Value)> = match (q.m.as_str(), p) {
        ("GET", "estado") => Ok((200, json!({"pc": cel.pareado().map(|v| v["n"].clone()), "caminho": cel.caminho().await, "versao": cel.cfg.versao}))),
        ("POST", "parear") => cel.parear(q.corpo["link"].as_str().unwrap_or("")).await.map(|v| (200, v)),
        ("POST", "entrar") => cel.entrar(&q.corpo).await,
        ("GET", "espera") => cel.espera().await.map(|v| (200, v)),
        ("POST", "sair") => { cel.sair(q.corpo["avisa"] != false).await; Ok((200, json!({}))) }
        ("POST", "baixar") => {
            let (id, nome, qual) = (q.corpo["id"].as_str().unwrap_or("").to_string(), q.corpo["nome"].as_str().unwrap_or("").to_string(), q.corpo["q"].as_str().unwrap_or("").to_string());
            cel.baixa.lock().unwrap().clear();
            tokio::spawn(async move { let _ = cel.clone().baixar(id, nome, qual).await; });
            Ok((200, json!({})))
        }
        ("GET", "baixar") => { let v = cel.baixa.lock().unwrap().values().next().cloned().unwrap_or_default(); Ok((200, v)) }
        _ => Ok((404, json!({"erro": "Não existe."}))),
    };
    let (c, v) = r.map(|(c, v)| (c as u64, v)).unwrap_or_else(|e| falha(&e));
    da(s, c, &v).await
}

/// Leva o pedido ate o PC. Imagens ficam guardadas; as listas tambem, para quando o PC estiver desligado.
async fn pc(cel: Arc<Cel>, s: &mut TcpStream, q: &Pedido, p: &str) -> std::io::Result<()> {
    let imagem = p.starts_with("img/") || p.starts_with("mini/") || p.starts_with("lolimg/") || p.starts_with("pag/") || p.starts_with("fig/");
    let guarda = cel.cfg.cache.join("guarda").join(sha(p.as_bytes()));
    let get = q.m == "GET";
    if imagem {
        if let Ok(b) = std::fs::read(&guarda) {
            let t = if b.starts_with(&[0x89]) { "image/png" } else if b.starts_with(b"RIFF") { "image/webp" } else if b.starts_with(b"GIF8") { "image/gif" } else if b.get(4..12) == Some(b"ftypavif") { "image/avif" } else if b.starts_with(b"<") { "image/svg+xml" } else { "image/jpeg" };
            cab(s, 200, t, b.len() as u64, "Cache-Control: private, max-age=604800, immutable\r\n").await?;
            return s.write_all(&b).await;
        }
    }
    let (h, mut r) = match cel.pede(&q.m, &format!("/{p}"), q.faixa.as_deref(), &q.corpo).await {
        Ok(x) => x,
        Err(e) => {
            let (c, v) = falha(&e);
            return da(s, c, &v).await;
        }
    };
    let (code, t, n) = (h["s"].as_u64().unwrap_or(500), h["t"].as_str().unwrap_or("application/json; charset=utf-8").replace(['\r', '\n'], ""), h["n"].as_u64().unwrap_or(0));
    if p.starts_with("video/") {
        let mut m = "Accept-Ranges: bytes\r\nCache-Control: no-store\r\n".to_string();
        if code == 206 {
            m += &format!("Content-Range: bytes {}-{}/{}\r\n", h["de"], h["ate"], h["tam"]);
        }
        cab(s, code, &t, n, &m).await?;
        let mut b = vec![0u8; 128 << 10];
        // se a tela desistir do video, a escrita falha e o canal com o PC fecha junto
        while let Ok(Some(k)) = r.read(&mut b).await {
            s.write_all(&b[..k]).await?;
        }
        return Ok(());
    }
    let Ok(b) = r.read_to_end(16 << 20).await else {
        let (c, v) = falha(FORA);
        return da(s, c, &v).await;
    };
    if get && code == 200 && b.len() as u64 == n {
        let _ = std::fs::write(&guarda, &b);
    }
    cab(s, code, &t, b.len() as u64, if imagem { "Cache-Control: private, max-age=604800, immutable\r\n" } else { "Cache-Control: no-store\r\n" }).await?;
    s.write_all(&b).await
}

/// Nao deixa o que fica guardado passar do limite: saem os mais antigos.
pub fn limpa(cel: &Cel, max: u64) {
    let Ok(d) = std::fs::read_dir(cel.cfg.cache.join("guarda")) else { return };
    let mut l: Vec<_> = d.flatten().filter_map(|e| e.metadata().ok().map(|m| (m.modified().ok(), m.len(), e.path()))).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    let mut n = 0;
    for (_, t, p) in l {
        n += t;
        if n > max {
            let _ = std::fs::remove_file(p);
        }
    }
}
