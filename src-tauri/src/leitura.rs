//! Ler no celular o manga e a novel que estao no PC. O celular recebe um codigo por arquivo, nunca o caminho.
use crate::{livro, local, quadrinho, App, R};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Arq {
    item: i64,
    v: Value,
    irmaos: Arc<Value>,
}
enum Coisa {
    Cap(Arc<quadrinho::Cap>),
    Livro(Arc<livro::Livro>),
}
struct Aberto {
    k: String,
    c: Coisa,
    uso: Instant,
}
static ARQS: Mutex<Option<HashMap<String, Arq>>> = Mutex::new(None);
static ABERTOS: Mutex<Vec<Aberto>> = Mutex::new(vec![]);
const SUMIU: &str = "Esse arquivo não está mais no PC.";

/// O recado do PC diz a pasta; o celular nunca ve pasta nenhuma.
fn sem_pasta(e: String) -> String {
    if e.starts_with("Não achei ") { "Não achei os arquivos dessa obra no PC. O HD está ligado, ou a pasta mudou de lugar?".into() } else { e }
}

/// Os capitulos e volumes que o PC tem desta obra.
pub fn lista(a: &App, id: i64) -> R<Value> {
    let (l, prox, outros) = {
        let c = a.db.lock().unwrap();
        // o que o leitor nao abre fica de fora, e o celular diz por que
        let (l, x): (Vec<Value>, Vec<Value>) = local::lista(&c, id).map_err(sem_pasta)?.into_iter().partition(|x| matches!(x["tipo"].as_str(), Some("zip" | "pasta" | "livro")));
        let p = local::falta(&c, id, &l);
        (l, p, x)
    };
    let irmaos = Arc::new(json!(l));
    let mut g = ARQS.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    let v: Vec<Value> = l.iter().enumerate().map(|(i, x)| {
        let p = x["path"].as_str().unwrap_or("");
        // arquivo trocado por outro com o mesmo nome ganha outro codigo: o celular guarda as paginas
        let m2 = std::fs::metadata(p).ok();
        let mudou = m2.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let k = crate::celular::codigo(&format!("{p}|{}|{mudou}", m2.map_or(0, |m| m.len())));
        m.insert(k.clone(), Arq { item: id, v: x.clone(), irmaos: irmaos.clone() });
        json!({"k": k, "nome": x["nome"], "num": x["num"], "vol": x["vol"], "ate": x["ate"], "visto": x["visto"], "pos": x["pos"], "dur": x["dur"], "livro": x["tipo"] == "livro", "prox": i == prox.unwrap_or(0)})
    }).collect();
    let mut fora: Vec<String> = outros.iter().filter_map(|x| std::path::Path::new(x["path"].as_str()?).extension().map(|e| e.to_string_lossy().to_uppercase())).collect();
    let n = fora.len();
    fora.sort();
    fora.dedup();
    Ok(json!({"caps": v, "acabou": prox.is_none(), "fora": {"n": n, "tipos": fora}}))
}

fn arq<T>(k: &str, f: impl FnOnce(&Arq) -> T) -> R<T> {
    ARQS.lock().unwrap().as_ref().and_then(|m| m.get(k)).map(f).ok_or_else(|| SUMIU.to_string())
}

/// Solta o que ninguem le ha um tempo, e no maximo tres arquivos ficam abertos.
pub fn limpa(tudo: bool) {
    let fora: Vec<Aberto> = {
        let mut g = ABERTOS.lock().unwrap();
        if tudo { std::mem::take(&mut *g) } else {
            g.sort_by_key(|x| std::cmp::Reverse(x.uso));
            let n = g.iter().take(3).filter(|x| x.uso.elapsed() < Duration::from_secs(900)).count();
            g.split_off(n)
        }
    };
    drop(fora);
}

fn coisa(a: &App, k: &str) -> R<Coisa> {
    let acha = || {
        let mut g = ABERTOS.lock().unwrap();
        g.iter_mut().find(|x| x.k == k).map(|x| {
            x.uso = Instant::now();
            match &x.c { Coisa::Cap(c) => Coisa::Cap(c.clone()), Coisa::Livro(l) => Coisa::Livro(l.clone()) }
        })
    };
    if let Some(c) = acha() {
        return Ok(c);
    }
    let (p, livro) = arq(k, |x| (x.v["path"].as_str().unwrap_or("").to_string(), x.v["tipo"] == "livro"))?;
    let c = if livro { Coisa::Livro(Arc::new(livro::abre(Path::new(&p))?)) } else { Coisa::Cap(Arc::new(quadrinho::abre(Path::new(&p), &a.dir.join("leitor"))?)) };
    let n = match &c { Coisa::Cap(c) => Coisa::Cap(c.clone()), Coisa::Livro(l) => Coisa::Livro(l.clone()) };
    if let Some(c) = acha() {
        return Ok(c); // outro pedido abriu no meio tempo
    }
    ABERTOS.lock().unwrap().push(Aberto { k: k.into(), c: n, uso: Instant::now() });
    limpa(false);
    Ok(c)
}

pub fn abre(a: &App, k: &str) -> R<Value> {
    let c = coisa(a, k)?;
    let (p, item, v) = arq(k, |x| (x.v["path"].as_str().unwrap_or("").to_string(), x.item, x.v.clone()))?;
    let mut r = match &c {
        Coisa::Livro(l) => crate::livro_json(a, l, &p),
        Coisa::Cap(c) => {
            let pos: f64 = a.db.lock().unwrap().query_row("SELECT pos FROM videos WHERE path=?1 AND pos<dur-1", [&p], |r| r.get(0)).unwrap_or(0.0);
            json!({"n": c.pags.len(), "pos": pos})
        }
    };
    r["item"] = json!(item);
    for k in ["nome", "num", "vol", "ate"] {
        r[k] = v[k].clone();
    }
    Ok(r)
}

/// A imagem no tamanho que a internet do celular aguenta. `q`: vazio (Wi-Fi), menor ou leve.
fn encolhe(b: Vec<u8>, t: &'static str, q: &str) -> (Vec<u8>, &'static str) {
    let (larg, qual, folga) = match q { "leve" => (720, 50, 90 << 10), "menor" => (1080, 72, 260 << 10), _ => (1600, 84, 1 << 20) };
    if b.len() <= folga || t == "image/svg+xml" {
        return (b, t);
    }
    let mut l = image::ImageReader::new(std::io::Cursor::new(&b));
    let mut lim = image::Limits::default();
    lim.max_alloc = Some(400 << 20);
    l.limits(lim);
    let Some(i) = l.with_guessed_format().ok().and_then(|x| x.decode().ok()) else { return (b, t) };
    // pagina muito comprida (manhwa em tira) conta pela largura
    let i = if i.width() > larg { i.resize(larg, u32::MAX, image::imageops::FilterType::Triangle) } else { i };
    let mut o = vec![];
    match image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, qual).encode_image(&i.to_rgb8()) {
        Ok(()) if o.len() < b.len() => (o, "image/jpeg"),
        _ => (b, t),
    }
}

pub fn pagina(a: &App, k: &str, n: usize, q: &str) -> Option<(Vec<u8>, &'static str)> {
    let Coisa::Cap(c) = coisa(a, k).ok()? else { return None };
    let (b, t) = quadrinho::pagina(&c, n)?;
    Some(encolhe(b, t, q))
}

fn livro_de(a: &App, k: &str) -> R<Arc<livro::Livro>> {
    match coisa(a, k)? { Coisa::Livro(l) => Ok(l), _ => Err(SUMIU.into()) }
}

pub fn parte(a: &App, k: &str, i: usize) -> R<Value> {
    let (t, base) = livro_de(a, k)?.secao(i).ok_or("Essa parte não abriu. O arquivo está com defeito?")?;
    Ok(json!({"t": t, "html": !base.is_empty()}))
}

pub fn figura(a: &App, k: &str, i: usize, h: &str, q: &str) -> Option<(Vec<u8>, &'static str)> {
    let (b, t) = livro_de(a, k).ok()?.imagem(i, h)?;
    Some(encolhe(b, t, q))
}

pub fn destino(a: &App, k: &str, i: usize, h: &str) -> Value {
    livro_de(a, k).ok().and_then(|l| l.destino(i, h)).map(|(s, a)| json!({"s": s, "a": a})).unwrap_or_default()
}

/// Onde a pessoa parou. Devolve a marca nova, se andou.
pub fn leu(a: &App, k: &str, b: &Value) -> R<Value> {
    let (item, v, irmaos) = arq(k, |x| (x.item, x.v.clone(), x.irmaos.clone()))?;
    let m = match coisa(a, k)? {
        Coisa::Livro(l) => {
            let idx = irmaos.as_array().and_then(|l| l.iter().position(|x| x["path"] == v["path"])).ok_or(SUMIU)?;
            crate::livro_anda(a, &l, &irmaos, idx, Some(item), b["pos"].as_f64().unwrap_or(0.0), b["feita"].as_u64().map(|x| x as usize))
        }
        Coisa::Cap(c) => {
            let (n, pag) = (c.pags.len(), b["pag"].as_u64().unwrap_or(0) as usize);
            let pag = pag.min(n - 1);
            let fim = pag + 1 >= n;
            local::guarda(&a.db.lock().unwrap(), v["path"].as_str().unwrap_or(""), Some(item), pag as f64, n as f64, fim);
            v["ate"].as_f64().or(v["num"].as_f64()).filter(|_| fim).and_then(|n| local::terminou(a, item, None, n))
        }
    };
    Ok(json!({"marca": m}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cabe_na_internet() {
        let mut i = image::RgbImage::new(2000, 2900);
        let mut s = 7u32;
        for p in i.pixels_mut() {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *p = image::Rgb([(s >> 24) as u8 & 0x3f, (s >> 16) as u8 & 0x3f, 90]);
        }
        let mut b = vec![];
        image::DynamicImage::from(i).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        for (q, w) in [("", 1600), ("menor", 1080), ("leve", 720)] {
            let (o, t) = encolhe(b.clone(), "image/png", q);
            let j = image::load_from_memory(&o).unwrap();
            assert!(t == "image/jpeg" && j.width() == w && o.len() < b.len() / 3, "{q} {}", o.len());
        }
        assert_eq!(encolhe(vec![1, 2, 3], "image/webp", "leve"), (vec![1, 2, 3], "image/webp"));
        let lixo = vec![9u8; 300 << 10];
        assert_eq!(encolhe(lixo.clone(), "image/gif", "leve").0, lixo);
    }
}
