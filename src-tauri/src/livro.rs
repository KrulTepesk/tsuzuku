//! Novels no PC: .epub e .txt. O texto vai cru para a janela do leitor, que so aproveita o que e texto e imagem.
use crate::R;
use std::collections::HashMap;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const TEXTO: u64 = 24 << 20;
const IMAGEM: u64 = 80 << 20;
const RUIM: &str = "Esse EPUB está com defeito ou o download não terminou.";

pub struct Secao {
    /// caminho dentro do epub; vazio no txt
    href: String,
    txt: String,
    pub tam: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entrada {
    pub titulo: String,
    pub sec: usize,
    pub ancora: String,
    pub nivel: usize,
}

#[derive(Default, Clone, Debug)]
pub struct Meta {
    pub titulo: String,
    pub autor: String,
    capa: String,
}

pub struct Livro {
    pub path: PathBuf,
    pub meta: Meta,
    pub secs: Vec<Secao>,
    pub indice: Vec<Entrada>,
    epub: bool,
}

/* ---------- um leitor de marcas que aguenta arquivo torto ---------- */

struct Marca<'a> {
    nome: String,
    fecha: bool,
    attrs: &'a str,
    /// onde a marca comeca e onde termina
    de: usize,
    ate: usize,
}

fn marcas(s: &str) -> Vec<Marca<'_>> {
    let (mut v, mut i) = (vec![], 0);
    while let Some(a) = s[i..].find('<').map(|x| x + i) {
        if s[a..].starts_with("<!--") {
            i = s[a..].find("-->").map(|x| a + x + 3).unwrap_or(s.len());
            continue;
        }
        let Some(b) = s[a..].find('>').map(|x| x + a) else { break };
        let t = s[a + 1..b].trim_end_matches('/');
        let fecha = t.starts_with('/');
        let t = t.trim_start_matches('/');
        let n = t.find(|c: char| c.is_whitespace()).unwrap_or(t.len());
        // "opf:item" e "item" sao a mesma coisa
        v.push(Marca { nome: t[..n].rsplit(':').next().unwrap_or("").to_lowercase(), fecha, attrs: &t[n..], de: a, ate: b + 1 });
        i = b + 1;
    }
    v
}

fn attr(a: &str, k: &str) -> Option<String> {
    let mut i = 0;
    while let Some(x) = a[i..].find(k).map(|x| x + i) {
        let antes = x == 0 || a[..x].ends_with(|c: char| c.is_whitespace() || c == ':');
        let r = a[x + k.len()..].trim_start();
        if let (true, Some(r)) = (antes, r.strip_prefix('=')) {
            let r = r.trim_start();
            let q = r.chars().next().filter(|c| *c == '"' || *c == '\'')?;
            return r[1..].find(q).map(|f| limpo(&r[1..1 + f]));
        }
        i = x + k.len();
    }
    None
}

/// Troca &amp; e companhia, tira marcas e junta espacos.
fn limpo(s: &str) -> String {
    let mut o = String::new();
    let mut dentro = false;
    for c in s.chars() {
        match c { '<' => dentro = true, '>' if dentro => { dentro = false; o.push(' ') } _ if !dentro => o.push(c), _ => {} }
    }
    let r = regex_lite::Regex::new(r"&(#x?[0-9a-fA-F]{1,6}|[a-zA-Z]{2,8});").unwrap();
    let o = r.replace_all(&o, |c: &regex_lite::Captures| match &c[1] {
        "amp" => "&".into(), "lt" => "<".into(), "gt" => ">".into(), "quot" => "\"".into(), "apos" => "'".into(), "nbsp" => " ".into(),
        x if x.starts_with("#x") => u32::from_str_radix(&x[2..], 16).ok().and_then(char::from_u32).map(String::from).unwrap_or_default(),
        x if x.starts_with('#') => x[1..].parse().ok().and_then(char::from_u32).map(String::from).unwrap_or_default(),
        _ => c[0].to_string(),
    }).to_string();
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Bytes para texto: UTF-8, UTF-16 com marca no comeco, ou o antigo do Windows.
fn texto(b: &[u8]) -> String {
    let u16s = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|x| f([x[0], x[1]])).collect::<Vec<_>>());
    match b {
        [0xff, 0xfe, r @ ..] => u16s(r, u16::from_le_bytes),
        [0xfe, 0xff, r @ ..] => u16s(r, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        _ => match std::str::from_utf8(b) {
            Ok(s) => s.into(),
            // quase todo em UTF-8, so com um defeito no meio (ou no fim, se foi cortado)
            Err(_) if String::from_utf8_lossy(b).matches('\u{fffd}').count() * 200 < b.len() && b.windows(2).any(|x| x[0] >= 0xc2 && (0x80..0xc0).contains(&x[1])) => String::from_utf8_lossy(b).into_owned(),
            Err(_) => b.iter().map(|c| match c {
                0x80 => '€', 0x82 => '‚', 0x83 => 'ƒ', 0x84 => '„', 0x85 => '…', 0x86 => '†', 0x87 => '‡', 0x88 => 'ˆ', 0x89 => '‰', 0x8a => 'Š', 0x8b => '‹', 0x8c => 'Œ', 0x8e => 'Ž',
                0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”', 0x95 => '•', 0x96 => '–', 0x97 => '—', 0x98 => '˜', 0x99 => '™', 0x9a => 'š', 0x9b => '›', 0x9c => 'œ', 0x9e => 'ž', 0x9f => 'Ÿ',
                c => *c as char,
            }).collect(),
        },
    }
}

/// "OEBPS/texto/c1.xhtml" + "../img/a.jpg" = "OEBPS/img/a.jpg"
fn junta(base: &str, h: &str) -> String {
    let h = pct(h.split(['#', '?']).next().unwrap_or(""));
    let mut v: Vec<&str> = if h.starts_with('/') { vec![] } else { base.rsplit_once('/').map(|x| x.0.split('/').collect()).unwrap_or_default() };
    for p in h.split('/') {
        match p { "" | "." => {} ".." => { v.pop(); } p => v.push(p) }
    }
    v.join("/")
}

/// %20 e companhia.
pub fn pct(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        let h = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| u8::from_str_radix(x, 16).ok());
        o.push(h.unwrap_or(b[i]));
        i += if h.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&o).into_owned()
}

type Z = zip::ZipArchive<BufReader<std::fs::File>>;

fn zip_abre(p: &Path) -> R<Z> {
    let f = std::fs::File::open(p).map_err(|_| "Não achei esse arquivo. Ele ainda está no mesmo lugar?")?;
    zip::ZipArchive::new(BufReader::new(f)).map_err(|_| RUIM.into())
}
fn le(z: &mut Z, nome: &str, max: u64) -> Option<Vec<u8>> {
    // alguns programas trocam maiusculas entre o indice e o arquivo
    let i = z.index_for_name(nome).or_else(|| { let n = nome.to_lowercase(); z.file_names().position(|x| x.to_lowercase() == n) })?;
    let f = z.by_index(i).ok()?;
    let mut b = vec![];
    f.take(max).read_to_end(&mut b).ok()?;
    Some(b)
}

struct Opf {
    meta: Meta,
    /// id -> (caminho, tipo, propriedades)
    itens: HashMap<String, (String, String, String)>,
    ordem: Vec<String>,
    ncx: Option<String>,
}

fn opf(z: &mut Z) -> R<Opf> {
    let c = texto(&le(z, "META-INF/container.xml", TEXTO).ok_or(RUIM)?);
    let base = marcas(&c).iter().find(|m| m.nome == "rootfile").and_then(|m| attr(m.attrs, "full-path")).ok_or(RUIM)?;
    // com trava de loja, o texto vem embaralhado. So a letra embaralhada nao atrapalha
    if let Some(e) = le(z, "META-INF/encryption.xml", TEXTO).map(|b| texto(&b)) {
        if marcas(&e).iter().any(|m| m.nome == "encryptionmethod" && !m.fecha && attr(m.attrs, "Algorithm").is_some_and(|a| !a.contains("idpf.org/2008/embedding") && !a.contains("ns.adobe.com/pdf/enc"))) {
            return Err("Esse livro tem a proteção da loja (DRM), e só abre no programa dela.".into());
        }
    }
    let s = texto(&le(z, &base, TEXTO).ok_or(RUIM)?);
    let mut o = Opf { meta: Meta::default(), itens: HashMap::new(), ordem: vec![], ncx: None };
    let (mut capa_id, mut fim) = (None, 0);
    let l = marcas(&s);
    for (k, m) in l.iter().enumerate().filter(|x| !x.1.fecha) {
        let dentro = || l[k + 1..].iter().find(|x| x.fecha && x.nome == m.nome).map(|f| limpo(&s[m.ate..f.de])).unwrap_or_default();
        match m.nome.as_str() {
            "title" if o.meta.titulo.is_empty() => o.meta.titulo = dentro(),
            "creator" if o.meta.autor.is_empty() => o.meta.autor = dentro(),
            "meta" if attr(m.attrs, "name").as_deref() == Some("cover") => capa_id = attr(m.attrs, "content"),
            "item" => if let (Some(id), Some(h)) = (attr(m.attrs, "id"), attr(m.attrs, "href")) {
                o.itens.insert(id, (junta(&base, &h), attr(m.attrs, "media-type").unwrap_or_default(), attr(m.attrs, "properties").unwrap_or_default()));
            },
            "spine" => o.ncx = attr(m.attrs, "toc"),
            "itemref" => if let Some(i) = attr(m.attrs, "idref") {
                // notas e avisos ficam fora da ordem, mas vao para o fim em vez de sumir
                if attr(m.attrs, "linear").as_deref() == Some("no") { o.ordem.push(i) } else { o.ordem.insert(fim, i); fim += 1 }
            },
            _ => {}
        }
    }
    let img = |x: &&(String, String, String)| x.1.starts_with("image/");
    o.meta.capa = o.itens.values().find(|x| x.2.split(' ').any(|p| p == "cover-image")).or_else(|| capa_id.and_then(|i| o.itens.get(&i))).filter(img)
        .or_else(|| o.itens.iter().filter(|(k, x)| x.1.starts_with("image/") && (k.to_lowercase().contains("cover") || x.0.to_lowercase().contains("cover"))).map(|x| x.1).min_by_key(|x| x.0.len()))
        .map(|x| x.0.clone()).unwrap_or_default();
    Ok(o)
}

/// Titulo, autor e capa, sem abrir o texto.
pub fn meta(p: &Path) -> Option<Meta> {
    if !e_epub(p) {
        return None;
    }
    opf(&mut zip_abre(p).ok()?).ok().map(|o| o.meta)
}
pub fn capa(p: &Path) -> Option<(Vec<u8>, &'static str)> {
    let mut z = zip_abre(p).ok()?;
    let c = opf(&mut z).ok()?.meta.capa;
    Some((le(&mut z, &c, IMAGEM)?, mime(&c)?)).filter(|x| !x.0.is_empty())
}

fn e_epub(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub"))
}
fn mime(n: &str) -> Option<&'static str> {
    Some(match n.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => "image/jpeg", "png" => "image/png", "gif" => "image/gif", "webp" => "image/webp", "avif" => "image/avif", "bmp" => "image/bmp", "svg" => "image/svg+xml",
        _ => return None,
    })
}

/// Indice do EPUB 3 (nav) ou do 2 (ncx): titulo, caminho, ancora e nivel.
fn indice(z: &mut Z, o: &Opf) -> Vec<(String, String, String, usize)> {
    let corta = |h: &str| h.split_once('#').map(|x| pct(x.1)).unwrap_or_default();
    let mut v = vec![];
    if let Some(n) = o.itens.values().find(|x| x.2.split(' ').any(|p| p == "nav")).map(|x| x.0.clone()) {
        let s = le(z, &n, TEXTO).map(|b| texto(&b)).unwrap_or_default();
        let l = marcas(&s);
        // o nav do indice; os outros sao lista de paginas e pontos do livro
        let de = l.iter().position(|m| m.nome == "nav" && !m.fecha && attr(m.attrs, "type").as_deref() == Some("toc")).or_else(|| l.iter().position(|m| m.nome == "nav" && !m.fecha));
        let mut nivel = 0usize;
        for (k, m) in l.iter().enumerate().skip(de.unwrap_or(0) + 1) {
            match (m.nome.as_str(), m.fecha) {
                ("nav", true) => break,
                ("ol", f) => nivel = if f { nivel.saturating_sub(1) } else { nivel + 1 },
                ("a", false) => if let (Some(h), Some(f)) = (attr(m.attrs, "href"), l[k + 1..].iter().find(|x| x.fecha && x.nome == "a")) {
                    v.push((limpo(&s[m.ate..f.de]), junta(&n, &h), corta(&h), nivel.saturating_sub(1)));
                },
                _ => {}
            }
        }
    }
    if v.is_empty() {
        let n = o.ncx.as_ref().and_then(|i| o.itens.get(i)).or_else(|| o.itens.values().find(|x| x.1 == "application/x-dtbncx+xml")).map(|x| x.0.clone());
        if let Some(n) = n {
            let s = le(z, &n, TEXTO).map(|b| texto(&b)).unwrap_or_default();
            let (mut nivel, mut t) = (0usize, String::new());
            let l = marcas(&s);
            for (k, m) in l.iter().enumerate() {
                match (m.nome.as_str(), m.fecha) {
                    ("navmap", true) => break,
                    ("navpoint", f) => nivel = if f { nivel.saturating_sub(1) } else { nivel + 1 },
                    ("text", false) if nivel > 0 => t = l[k + 1..].iter().find(|x| x.fecha).map(|f| limpo(&s[m.ate..f.de])).unwrap_or_default(),
                    ("content", false) if nivel > 0 => if let Some(h) = attr(m.attrs, "src") {
                        v.push((std::mem::take(&mut t), junta(&n, &h), corta(&h), nivel - 1));
                    },
                    _ => {}
                }
            }
        }
    }
    v.truncate(20_000);
    v
}

fn abre_epub(p: &Path) -> R<Livro> {
    let mut z = zip_abre(p)?;
    let o = opf(&mut z)?;
    let mut secs = vec![];
    for h in o.ordem.iter().filter_map(|i| o.itens.get(i)).filter(|x| x.1.contains("html") || x.1.is_empty() || x.1.contains("xml")).map(|x| &x.0) {
        // o que o indice promete e o arquivo nao tem fica de fora
        let n = h.to_lowercase();
        let Some(i) = z.index_for_name(h).or_else(|| z.file_names().position(|x| x.to_lowercase() == n)) else { continue };
        let tam = z.by_index_raw(i).map(|f| f.size()).unwrap_or(0);
        secs.push(Secao { href: h.clone(), txt: String::new(), tam });
    }
    if secs.is_empty() {
        return Err(RUIM.into());
    }
    let ind = indice(&mut z, &o).into_iter().filter(|x| !x.0.is_empty()).filter_map(|(titulo, h, ancora, nivel)| {
        let h = h.to_lowercase();
        Some(Entrada { titulo, sec: secs.iter().position(|s| s.href.to_lowercase() == h)?, ancora, nivel })
    }).collect();
    let mut meta = o.meta.clone();
    if meta.titulo.is_empty() {
        meta.titulo = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    }
    Ok(Livro { path: p.into(), meta, secs, indice: ind, epub: true })
}

/// Linha que e titulo de capitulo num .txt.
fn titulo_txt(l: &str) -> bool {
    let n = l.chars().count();
    (2..=120).contains(&n) && regex_lite::Regex::new(r"(?i)^\W*(?:(?:cap[ií]tulo|chapter|cap\.?|ch\.?|volume|vol\.?|livro|book|parte|part|arco|arc)\s*[#.:-]?\s*(?:\d+|[ivxlc]+)\b|(?:pr[óo]logo|prologue|ep[ií]logo|epilogue|interl[úu]dio|interlude|posf[áa]cio|afterword)\b.{0,60}$)").unwrap().is_match(&l.to_lowercase())
}

fn abre_txt(p: &Path) -> R<Livro> {
    let mut b = vec![];
    std::fs::File::open(p).map_err(|_| "Não achei esse arquivo. Ele ainda está no mesmo lugar?")?.take(TEXTO * 3).read_to_end(&mut b).map_err(|_| "Não consegui ler esse arquivo.")?;
    if b.iter().take(4000).filter(|c| **c == 0).count() > 40 && !matches!(b[..], [0xff, 0xfe, ..] | [0xfe, 0xff, ..]) {
        return Err("Esse arquivo não é de texto.".into());
    }
    let s = texto(&b).replace("\r\n", "\n").replace('\r', "\n");
    if s.trim().is_empty() {
        return Err("Esse arquivo está vazio.".into());
    }
    let (mut secs, mut ind): (Vec<Secao>, Vec<Entrada>) = (vec![], vec![]);
    let mut poe = |t: &str, x: &str| if !x.trim().is_empty() || !t.is_empty() {
        if !t.is_empty() {
            ind.push(Entrada { titulo: t.into(), sec: secs.len(), ancora: String::new(), nivel: 0 });
        }
        secs.push(Secao { href: String::new(), txt: x.trim_matches('\n').into(), tam: x.len() as u64 + 1 });
    };
    let linhas: Vec<&str> = s.split('\n').collect();
    let tits: Vec<usize> = linhas.iter().enumerate().filter(|(_, l)| titulo_txt(l.trim())).map(|x| x.0).collect();
    // um indice no comeco repete os titulos colados: vale so o que tem texto depois
    let tits: Vec<usize> = tits.iter().enumerate().filter(|(k, i)| linhas[**i + 1..tits.get(k + 1).copied().unwrap_or(linhas.len())].iter().any(|l| l.trim().len() > 1)).map(|x| *x.1).collect();
    if tits.is_empty() {
        // sem titulos: partes de tamanho bom para ler, sempre no fim de um paragrafo
        let (mut x, mut n) = (String::new(), 0);
        let muitas = s.len() > 60_000;
        for l in linhas {
            x.push_str(l);
            x.push('\n');
            if muitas && x.len() > 40_000 && l.trim().is_empty() || x.len() > 80_000 {
                n += 1;
                poe(&format!("Parte {n}"), &std::mem::take(&mut x));
            }
        }
        if !x.trim().is_empty() {
            poe(&if n > 0 { format!("Parte {}", n + 1) } else { String::new() }, &x);
        }
    } else {
        poe("", &linhas[..tits[0]].join("\n"));
        for (k, i) in tits.iter().enumerate() {
            poe(linhas[*i].trim(), &linhas[*i + 1..tits.get(k + 1).copied().unwrap_or(linhas.len())].join("\n"));
        }
    }
    let titulo = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    Ok(Livro { path: p.into(), meta: Meta { titulo, ..Default::default() }, secs, indice: ind, epub: false })
}

pub fn abre(p: &Path) -> R<Livro> {
    if e_epub(p) { abre_epub(p) } else { abre_txt(p) }
}

/// Numero do capitulo no titulo: "Chapter 12: O rei" ou "12. O rei".
pub fn numero(t: &str) -> Option<f64> {
    let r = regex_lite::Regex::new(r"(?i)^\W*(?:vol(?:ume)?\.?\s*\d+\W+)?(?:c(?:ap(?:[ií]tulo)?|h(?:apter|ap)?)?\.?\s*[#:-]?\s*)?0*(\d{1,4}(?:[.,]\d)?)(?:\s*$|\s*[.:)\-–—]|\s+\S)").unwrap();
    r.captures(&t.to_lowercase()).and_then(|c| c[1].replace(',', ".").parse().ok()).filter(|n| !(1900.0..2100.0).contains(n))
}

impl Livro {
    /// Os capitulos numerados e a secao em que cada um termina. Vazio quando a numeracao recomeca a cada volume:
    /// no volume 1 nao da para saber so por ele, e `seguido` diz se o 2 continua a conta.
    pub fn capitulos(&self, vol: Option<f64>, seguido: bool) -> Vec<(f64, usize)> {
        let v: Vec<(f64, usize)> = self.indice.iter().enumerate().filter_map(|(k, e)| {
            let n = numero(&e.titulo)?;
            // vai ate a secao antes do proximo item do indice, seja ele qual for
            let fim = self.indice[k + 1..].iter().find(|x| x.sec > e.sec || x.nivel <= e.nivel).map(|x| if x.sec > e.sec { x.sec - 1 } else { e.sec }).unwrap_or(self.secs.len() - 1);
            Some((n, fim))
        }).collect();
        let sobe = v.windows(2).all(|x| x[1].0 > x[0].0);
        if !sobe || vol.is_some() && !(seguido && vol == Some(1.0)) && v.first().is_none_or(|x| x.0 <= 1.0) { vec![] } else { v }
    }

    /// Ja leu o que interessa? Depois do ultimo capitulo costuma ter so notas e propaganda.
    pub fn acabou(&self, feita: usize) -> bool {
        let t: u64 = self.secs.iter().map(|s| s.tam).sum();
        feita + 1 >= self.secs.len() || self.secs[..=feita].iter().map(|s| s.tam).sum::<u64>() as f64 >= t as f64 * 0.95
    }

    pub fn secao(&self, i: usize) -> Option<(String, String)> {
        let s = self.secs.get(i)?;
        if !self.epub {
            return Some((s.txt.clone(), String::new()));
        }
        Some((texto(&le(&mut zip_abre(&self.path).ok()?, &s.href, TEXTO)?), s.href.clone()))
    }

    /// Uma imagem que o texto da secao `i` pediu.
    pub fn imagem(&self, i: usize, h: &str) -> Option<(Vec<u8>, &'static str)> {
        let n = junta(&self.secs.get(i).filter(|_| self.epub)?.href, h);
        let t = mime(&n)?;
        Some((le(&mut zip_abre(&self.path).ok()?, &n, IMAGEM)?, t))
    }

    /// Para onde vai um link de dentro do livro.
    pub fn destino(&self, i: usize, h: &str) -> Option<(usize, String)> {
        let a = h.split_once('#').map(|x| pct(x.1)).unwrap_or_default();
        if h.starts_with('#') {
            return Some((i, a));
        }
        let n = junta(&self.secs.get(i)?.href, h).to_lowercase();
        self.secs.iter().position(|s| s.href.to_lowercase() == n).map(|x| (x, a))
    }
}

/// O livro aberto na janela, com a posicao dele na lista.
#[derive(Default)]
pub struct Aberto(pub Mutex<Option<(usize, Arc<Livro>)>>);

impl Aberto {
    pub fn poe(&self, idx: usize, p: &str) -> R<Arc<Livro>> {
        if let Some((i, l)) = &*self.0.lock().unwrap() {
            if *i == idx && l.path == Path::new(p) {
                return Ok(l.clone());
            }
        }
        let l = Arc::new(abre(Path::new(p))?);
        *self.0.lock().unwrap() = Some((idx, l.clone()));
        Ok(l)
    }
    pub fn pega(&self) -> Option<Arc<Livro>> {
        self.0.lock().unwrap().as_ref().map(|x| x.1.clone())
    }
}

pub fn aqui(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub") || e.eq_ignore_ascii_case("txt"))
}

/// Nome da obra no titulo do EPUB: "Overlord, Vol. 3 (light novel)" -> "Overlord".
pub fn nome_da_obra(t: &str) -> String {
    let r = regex_lite::Regex::new(r"(?i)[\s,:;(\[–—-]*(?:\(?light novel\)?|\b(?:vol(?:ume)?|v|livro|book|tomo|parte|part)[ .#]*\d+\b.*|#\d+.*|\s\d{1,3}\s*$).*$").unwrap();
    let s = r.replace(t, "").trim().to_string();
    let s = s.trim_end_matches([',', ':', '-', '–', '—', ' ', '(', '[']).to_string();
    if s.chars().count() < 2 { t.trim().into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn faz(p: &Path, l: &[(&str, &str)]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(p).unwrap());
        for (n, t) in l {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }
    const CONT: (&str, &str) = ("META-INF/container.xml", r#"<?xml version="1.0"?><container><rootfiles><rootfile full-path="OEBPS/o.opf" media-type="x"/></rootfiles></container>"#);

    #[test]
    fn epub() {
        let d = std::env::temp_dir().join("tsu-livro");
        let _ = std::fs::create_dir_all(&d);
        let p = d.join("a.epub");
        let opf = |x: &str| format!(r#"<package><metadata><dc:title id="t">Overlord &amp; cia, Vol. 3</dc:title><dc:creator>Kugane Maruyama</dc:creator><meta name="cover" content="capa"/></metadata>
            <manifest><item id="capa" href="img/c%20a.jpg" media-type="image/jpeg"/>{x}<item id="a" href="t/um.xhtml" media-type="application/xhtml+xml"/><item href="t/dois.xhtml" id='b' media-type="application/xhtml+xml"/><item id="some" href="t/nao.xhtml" media-type="application/xhtml+xml"/></manifest>
            <spine toc="n"><itemref idref="nota" linear="no"/><itemref idref="a"/><itemref idref="some"/><itemref idref="b"/></spine></package>"#);
        let um = ("OEBPS/t/Um.xhtml", "<p>oi <img src='../img/c%20a.jpg'/></p>");
        let dois = ("OEBPS/t/dois.xhtml", "<p id='x'>fim</p>");
        let img = ("OEBPS/img/c a.jpg", "jpg");
        // epub 3
        let o3 = opf(r#"<item id="nv" properties="nav" href="nav.xhtml" media-type="application/xhtml+xml"/>"#);
        faz(&p, &[CONT, ("OEBPS/o.opf", &o3), um, dois, img, ("OEBPS/nav.xhtml", "<nav epub:type='landmarks'><ol><li><a href='x'>Capa</a></li></ol></nav><nav epub:type=\"toc\"><ol><li><a href=\"t/um.xhtml\">Chapter 1: <i>O</i> rei</a><ol><li><a href='t/dois.xhtml#x'>Chapter 2</a></li></ol></li></ol></nav>")]);
        let l = abre(&p).unwrap();
        assert_eq!((l.meta.titulo.as_str(), l.meta.autor.as_str(), l.secs.len()), ("Overlord & cia, Vol. 3", "Kugane Maruyama", 2));
        let e = |t: &str, sec, a: &str, nivel| Entrada { titulo: t.into(), sec, ancora: a.into(), nivel };
        assert_eq!(l.indice, [e("Chapter 1: O rei", 0, "", 0), e("Chapter 2", 1, "x", 1)]);
        assert_eq!(l.capitulos(None, false), [(1.0, 0), (2.0, 1)]);
        assert!(l.capitulos(Some(3.0), false).is_empty(), "o volume 3 recomeca do 1: nao mexe no capitulo");
        assert!(l.secao(0).unwrap().0.contains("oi") && l.imagem(0, "../img/c%20a.jpg").unwrap() == (b"jpg".to_vec(), "image/jpeg") && l.imagem(0, "../o.opf").is_none() && l.imagem(0, "../../../../x.jpg").is_none());
        assert_eq!(l.destino(0, "dois.xhtml#x"), Some((1, "x".into())));
        assert_eq!(capa(&p).unwrap().0, b"jpg");
        assert_eq!(nome_da_obra(&meta(&p).unwrap().titulo), "Overlord & cia");
        // epub 2
        let o2 = opf(r#"<item id="n" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#);
        faz(&p, &[CONT, ("OEBPS/o.opf", &o2), um, dois, img, ("OEBPS/toc.ncx", "<ncx><docTitle><text>Livro</text></docTitle><navMap><navPoint id='a'><navLabel><text>Prólogo</text></navLabel><content src='t/um.xhtml'/></navPoint><navPoint><navLabel><text>7. Volta</text></navLabel><content src='t/dois.xhtml'/></navPoint></navMap></ncx>")]);
        let l = abre(&p).unwrap();
        assert_eq!(l.indice, [e("Prólogo", 0, "", 0), e("7. Volta", 1, "", 0)]);
        assert_eq!(l.capitulos(Some(3.0), false), [(7.0, 1)]);
        // com trava da loja, torto e cortado
        faz(&p, &[CONT, ("OEBPS/o.opf", &o2), um, ("META-INF/encryption.xml", "<enc:EncryptionMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#aes128-cbc\"/>")]);
        assert!(abre(&p).err().unwrap().contains("DRM"));
        faz(&p, &[CONT, ("OEBPS/o.opf", "<package <item id= <<>> href")]);
        assert_eq!(abre(&p).err().unwrap(), RUIM);
        let b = std::fs::read(&p).unwrap();
        std::fs::write(&p, &b[..b.len() / 2]).unwrap();
        assert_eq!(abre(&p).err().unwrap(), RUIM);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn txt() {
        let d = std::env::temp_dir().join("tsu-livro-txt");
        let _ = std::fs::create_dir_all(&d);
        let p = d.join("a.txt");
        std::fs::write(&p, "Minha novel\n\nCapítulo 1\nCapítulo 2\n\nCapítulo 1 - Começo\n\nOi.\n\nCAPÍTULO 2\nEle leu o capítulo 3 e parou.\n\nEpílogo\nFim.").unwrap();
        let l = abre(&p).unwrap();
        assert_eq!(l.indice.iter().map(|x| (x.titulo.as_str(), x.sec)).collect::<Vec<_>>(), [("Capítulo 1 - Começo", 1), ("CAPÍTULO 2", 2), ("Epílogo", 3)]);
        assert!(l.secao(2).unwrap().0.contains("parou"));
        assert_eq!(l.capitulos(None, false), [(1.0, 1), (2.0, 2)]);
        std::fs::write(&p, b"n\xe3o \x93sei\x94").unwrap();
        assert_eq!(abre(&p).unwrap().secao(0).unwrap().0, "não “sei”");
        std::fs::write(&p, [&[0xff, 0xfe][..], &"ação".encode_utf16().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()].concat()).unwrap();
        assert_eq!(abre(&p).unwrap().secao(0).unwrap().0, "ação");
        std::fs::write(&p, "Um paragrafo de texto corrido.\n\n".repeat(6000)).unwrap();
        let l = abre(&p).unwrap();
        assert!(l.secs.len() > 3 && l.indice[0].titulo == "Parte 1" && l.capitulos(None, false).is_empty());
        std::fs::write(&p, vec![0u8; 9000]).unwrap();
        assert!(abre(&p).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nomes() {
        for (t, n) in [("Chapter 12: O rei", Some(12.0)), ("12. O rei", Some(12.0)), ("Capítulo 3,5", Some(3.5)), ("Vol 2 Chapter 9", Some(9.0)), ("1984", None), ("Prólogo", None), ("Ch.100 - a", Some(100.0)), ("Parte 2", None), ("7", Some(7.0))] {
            assert_eq!(numero(t), n, "{t}");
        }
        for (t, n) in [("Overlord, Vol. 3 (light novel)", "Overlord"), ("Re:ZERO -Starting Life in Another World-, Vol. 12", "Re:ZERO -Starting Life in Another World"), ("Lord of the Mysteries", "Lord of the Mysteries"), ("Sword Art Online 5", "Sword Art Online"), ("86--EIGHTY-SIX, Vol. 1 (light novel)", "86--EIGHTY-SIX"), ("1Q84", "1Q84")] {
            assert_eq!(nome_da_obra(t), n, "{t}");
        }
    }
}
