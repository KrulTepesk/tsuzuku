//! Capitulos de manga no PC: pasta com imagens, .cbz (zip) e .cbr (rar). Nada e extraido para perto do arquivo.
use crate::{local, R};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const IMAGEM: [&str; 9] = ["jpg", "jpeg", "jpe", "jfif", "png", "webp", "gif", "avif", "bmp"];
/// Maior imagem que o leitor aceita. Um arquivo feito para encher a memoria para aqui.
const MAIOR: u64 = 120 << 20;
/// Mais do que isso nao e um quadrinho.
const MUITAS: usize = 5000;

fn ext(n: &str) -> String {
    Path::new(n).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
fn e_pagina(n: &str) -> bool {
    let n = n.replace('\\', "/");
    IMAGEM.contains(&ext(&n).as_str()) && !n.starts_with("__MACOSX") && !n.rsplit('/').next().unwrap_or("").starts_with("._")
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Tipo {
    Zip,
    Rar,
}

/// O que o arquivo e de verdade. Muito .cbr e um zip com outro nome, e o contrario tambem.
pub fn tipo(p: &Path) -> R<Tipo> {
    let mut b = [0u8; 8];
    let n = std::fs::File::open(p).and_then(|mut f| f.read(&mut b)).map_err(|_| "Não consegui abrir esse arquivo. Ele ainda está no mesmo lugar?")?;
    match &b[..n] {
        [b'P', b'K', 3, 4, ..] | [b'P', b'K', 5, 6, ..] | [b'P', b'K', 7, 8, ..] => Ok(Tipo::Zip),
        [b'R', b'a', b'r', b'!', 0x1a, 7, ..] => Ok(Tipo::Rar),
        [b'7', b'z', 0xbc, 0xaf, 0x27, 0x1c, ..] => Err("Esse arquivo é um 7-Zip. O leitor abre CBZ e CBR.".into()),
        [b'%', b'P', b'D', b'F', ..] => Err("Esse arquivo é um PDF. O leitor abre CBZ e CBR.".into()),
        _ => Err("Esse arquivo não é um CBZ ou CBR válido. O download terminou?".into()),
    }
}

enum Fonte {
    Pasta,
    Zip,
    Rar,
    /// rar "solido": so da para ler em ordem, entao as paginas saem para uma pasta temporaria
    Solido(Solido),
}

pub struct Cap {
    pub path: PathBuf,
    /// nome da pagina e a posicao dela dentro do arquivo
    pub pags: Vec<(String, usize)>,
    fonte: Fonte,
}

/// O codigo do UnRAR guarda os erros num lugar so: um pedido de cada vez.
static RAR: Mutex<()> = Mutex::new(());
fn rar_trava() -> std::sync::MutexGuard<'static, ()> {
    RAR.lock().unwrap_or_else(|e| e.into_inner())
}
const SENHA: &str = "Esse arquivo tem senha, e o leitor não abre arquivo com senha.";
fn rar_erro(e: unrar_ng::error::UnrarError) -> String {
    use unrar_ng::error::Code::*;
    match e.code {
        MissingPassword | BadPassword => SENHA,
        EOpen => "Não consegui abrir esse arquivo. Se ele veio em partes, todas precisam estar na mesma pasta.",
        _ => "Esse CBR está com defeito ou o download não terminou.",
    }.into()
}

struct Lista {
    pags: Vec<(String, usize)>,
    solido: bool,
}

fn rar_lista(p: &Path) -> R<Lista> {
    let _t = rar_trava();
    let a = unrar_ng::Archive::new(p).open_for_listing().map_err(rar_erro)?;
    if a.has_encrypted_headers() {
        return Err(SENHA.into());
    }
    let solido = a.is_solid();
    let (mut pags, mut senha) = (vec![], false);
    for (i, x) in a.enumerate() {
        // arquivo cortado no fim: mostra o que da para ler
        let x = match x { Ok(x) => x, Err(e) if pags.is_empty() => return Err(rar_erro(e)), Err(_) => break };
        let n = x.filename.to_string_lossy().to_string();
        if x.is_file() && e_pagina(&n) && x.unpacked_size <= MAIOR && pags.len() < MUITAS {
            senha |= x.is_encrypted();
            pags.push((n, i));
        }
    }
    if senha { Err(SENHA.into()) } else { Ok(Lista { pags, solido }) }
}

fn rar_le(p: &Path, qual: usize) -> Option<Vec<u8>> {
    let _t = rar_trava();
    let mut a = unrar_ng::Archive::new(p).open_for_processing().ok()?;
    let mut i = 0;
    while let Some(x) = a.read_header().ok()? {
        if i == qual {
            return if x.entry().unpacked_size <= MAIOR { x.read().ok().map(|x| x.0) } else { None };
        }
        a = x.skip().ok()?;
        i += 1;
    }
    None
}

#[derive(Default)]
struct Saiu {
    prontas: Vec<usize>,
    fim: bool,
}

/// As paginas de um rar solido, saindo em ordem numa linha separada.
struct Solido {
    dir: PathBuf,
    st: Arc<(Mutex<Saiu>, Condvar)>,
    para: Arc<AtomicBool>,
}

impl Solido {
    fn novo(p: &Path, pags: &[(String, usize)], tmp: &Path) -> R<Self> {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = tmp.join(format!("{}-{}", std::process::id(), N.fetch_add(1, SeqCst)));
        std::fs::create_dir_all(&dir).map_err(|_| "Não consegui preparar esse CBR. O disco está cheio?")?;
        let (st, para) = (Arc::new((Mutex::new(Saiu::default()), Condvar::new())), Arc::new(AtomicBool::new(false)));
        let quais: std::collections::HashSet<usize> = pags.iter().map(|x| x.1).collect();
        let (p, d, s, f) = (p.to_path_buf(), dir.clone(), st.clone(), para.clone());
        std::thread::spawn(move || {
            crate::sys::devagar();
            let roda = || -> Option<()> {
                let mut a = { let _t = rar_trava(); unrar_ng::Archive::new(&p).open_for_processing().ok()? };
                let (mut i, mut falta) = (0, quais.len());
                while falta > 0 && !f.load(SeqCst) {
                    let _t = rar_trava();
                    let x = a.read_header().ok()??;
                    if quais.contains(&i) {
                        let (b, y) = x.read().ok()?;
                        a = y;
                        drop(_t);
                        std::fs::write(d.join(i.to_string()), b).ok()?;
                        s.0.lock().unwrap().prontas.push(i);
                        s.1.notify_all();
                        falta -= 1;
                    } else {
                        a = x.skip().ok()?;
                    }
                    i += 1;
                }
                Some(())
            };
            let _ = roda();
            s.0.lock().unwrap().fim = true;
            s.1.notify_all();
            if f.load(SeqCst) {
                let _ = std::fs::remove_dir_all(&d);
            }
        });
        Ok(Self { dir, st, para })
    }

    fn le(&self, qual: usize) -> Option<Vec<u8>> {
        let ate = Instant::now() + Duration::from_secs(180);
        let mut g = self.st.0.lock().unwrap();
        while !g.prontas.contains(&qual) {
            if g.fim || self.para.load(SeqCst) || Instant::now() > ate {
                return None;
            }
            g = self.st.1.wait_timeout(g, Duration::from_millis(500)).unwrap().0;
        }
        drop(g);
        std::fs::read(self.dir.join(qual.to_string())).ok()
    }
}

impl Drop for Solido {
    fn drop(&mut self) {
        self.para.store(true, SeqCst);
        self.st.1.notify_all();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// O que sobrou de quando o PC desligou no meio da leitura.
pub fn limpa(tmp: &Path) {
    let _ = std::fs::remove_dir_all(tmp);
}

fn zip_abre(p: &Path) -> R<zip::ZipArchive<std::io::BufReader<std::fs::File>>> {
    zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(p).map_err(|_| "Não consegui abrir esse arquivo.")?)).map_err(|_| "Esse CBZ está com defeito ou o download não terminou.".into())
}

fn zip_lista<T: Read + Seek>(z: &mut zip::ZipArchive<T>) -> R<Vec<(String, usize)>> {
    let mut v = vec![];
    for i in 0..z.len() {
        let Ok(f) = z.by_index_raw(i) else { continue };
        let n = f.name().to_string();
        if f.is_file() && e_pagina(&n) && f.size() <= MAIOR && v.len() < MUITAS {
            if f.encrypted() {
                return Err(SENHA.into());
            }
            v.push((n, i));
        }
    }
    Ok(v)
}

pub fn abre(path: &Path, tmp: &Path) -> R<Cap> {
    let (mut pags, rar) = if path.is_file() {
        match tipo(path)? {
            Tipo::Zip => (zip_lista(&mut zip_abre(path)?)?, None),
            Tipo::Rar => {
                let l = rar_lista(path)?;
                (l.pags, Some(l.solido))
            }
        }
    } else {
        (std::fs::read_dir(path).map_err(|_| "Não achei a pasta desse capítulo.")?.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| e_pagina(n)).map(|n| (n, 0)).collect(), None)
    };
    if pags.is_empty() {
        return Err("Não tem nenhuma imagem nesse arquivo.".into());
    }
    pags.sort_by(|a, b| local::natural(&a.0, &b.0));
    let fonte = match rar {
        None if path.is_file() => Fonte::Zip,
        None => Fonte::Pasta,
        Some(false) => Fonte::Rar,
        Some(true) => Fonte::Solido(Solido::novo(path, &pags, tmp)?),
    };
    Ok(Cap { path: path.into(), pags, fonte })
}

/// So diz se da para abrir, sem extrair nada.
pub fn confere(path: &Path) -> R<()> {
    let n = if !path.is_file() {
        std::fs::read_dir(path).map_err(|_| "Não achei essa pasta.")?.flatten().filter(|e| e_pagina(&e.file_name().to_string_lossy())).count()
    } else {
        match tipo(path)? { Tipo::Zip => zip_lista(&mut zip_abre(path)?)?.len(), Tipo::Rar => rar_lista(path)?.pags.len() }
    };
    if n == 0 { Err("Não tem nenhuma imagem nesse arquivo.".into()) } else { Ok(()) }
}

pub fn pagina(cap: &Cap, n: usize) -> Option<(Vec<u8>, &'static str)> {
    let (nome, i) = cap.pags.get(n)?;
    let b = match &cap.fonte {
        Fonte::Pasta => std::fs::read(cap.path.join(nome)).ok()?,
        Fonte::Rar => rar_le(&cap.path, *i)?,
        Fonte::Solido(s) => s.le(*i)?,
        Fonte::Zip => {
            let mut z = zip_abre(&cap.path).ok()?;
            let f = z.by_index(*i).ok()?;
            let mut b = vec![];
            f.take(MAIOR).read_to_end(&mut b).ok()?;
            b
        }
    };
    let t = match ext(nome).as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        _ => "image/jpeg",
    };
    Some((b, t))
}

/// O capitulo aberto no leitor e o seguinte, ja adiantado, com a posicao de cada um na lista.
/// A pagina pede as imagens pelo numero, nunca por um caminho.
#[derive(Default)]
pub struct Manga(pub Mutex<Vec<(usize, Arc<Cap>)>>);

impl Manga {
    /// Garante o capitulo `idx` na memoria e solta os que ficaram longe. Devolve quantas paginas ele tem.
    pub fn poe(&self, idx: usize, path: &str, tmp: &Path) -> R<usize> {
        {
            let mut g = self.0.lock().unwrap();
            g.retain(|x| x.0.abs_diff(idx) <= 1);
            if let Some(x) = g.iter().find(|x| x.0 == idx && x.1.path == Path::new(path)) {
                return Ok(x.1.pags.len());
            }
        }
        // fora da trava: um arquivo grande nao segura as paginas do que ja esta aberto
        let c = Arc::new(abre(Path::new(path), tmp)?);
        let n = c.pags.len();
        let mut g = self.0.lock().unwrap();
        g.retain(|x| x.0 != idx);
        g.push((idx, c));
        Ok(n)
    }
    pub fn pega(&self, idx: usize) -> Option<Arc<Cap>> {
        self.0.lock().unwrap().iter().find(|x| x.0 == idx).map(|x| x.1.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn caixa(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tsu-quadrinho-{n}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("x/Cap 1")).unwrap();
        // paginas com tamanho e conteudo diferentes, para saber que veio a certa
        for i in 1..=12u8 {
            std::fs::write(d.join(format!("x/Cap 1/pág {i}.jpg")), vec![i; 30_000 + i as usize * 7]).unwrap();
        }
        std::fs::write(d.join("x/Cap 1/leia.txt"), "oi").unwrap();
        std::fs::write(d.join("x/Cap 1/._pág 1.jpg"), "lixo").unwrap();
        d
    }
    fn confere(c: &Cap) {
        assert_eq!(c.pags.len(), 12, "{:?}", c.pags);
        for i in [11, 0, 5, 9, 1] {
            let (b, t) = pagina(c, i).unwrap();
            assert!(b.len() == 30_000 + (i + 1) * 7 && b[0] == i as u8 + 1 && t == "image/jpeg", "{i} {} {}", b.len(), b[0]);
        }
        assert!(pagina(c, 12).is_none());
    }

    /// Precisa do programa `rar`, que so existe na maquina onde o app e feito.
    #[test]
    fn rar() {
        if Command::new("rar").output().is_err() {
            return;
        }
        let d = caixa("rar");
        let faz = |n: &str, op: &[&str]| {
            let s = Command::new("rar").current_dir(d.join("x")).args(["a", "-r", "-idq"]).args(op).arg(d.join(n)).arg("Cap 1").status().unwrap();
            assert!(s.success());
            d.join(n)
        };
        let tmp = d.join("tmp");
        for (n, op) in [("normal.cbr", vec!["-s-"]), ("solido.cbr", vec!["-s"]), ("guardado.cbr", vec!["-m0"]), ("rar4.cbr", vec!["-ma4"]), ("rar4s.cbr", vec!["-ma4", "-s"]), ("trocado.cbz", vec![])] {
            // as versoes novas do rar nao fazem mais o formato 4
            if op.contains(&"-ma4") && !Command::new("rar").current_dir(d.join("x")).args(["a", "-idq", "-ma4"]).arg(d.join("t.rar")).arg("Cap 1").status().unwrap().success() {
                continue;
            }
            let p = faz(n, &op);
            assert_eq!(tipo(&p), Ok(Tipo::Rar));
            let c = abre(&p, &tmp).unwrap();
            assert_eq!(matches!(c.fonte, Fonte::Solido(_)), op.contains(&"-s"), "{n}");
            confere(&c);
        }
        // fechou, sumiu a pasta temporaria
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 0);
        assert_eq!(abre(&faz("senha.cbr", &["-psegredo"]), &tmp).err().unwrap(), SENHA);
        assert_eq!(abre(&faz("senha2.cbr", &["-hpsegredo"]), &tmp).err().unwrap(), SENHA);
        // cortado no meio: nao trava nem derruba, e o que da para ler aparece
        let b = std::fs::read(d.join("guardado.cbr")).unwrap();
        for corte in [9, 60, b.len() / 2, b.len() - 20] {
            let p = d.join("cortado.cbr");
            std::fs::write(&p, &b[..corte]).unwrap();
            if let Ok(c) = abre(&p, &tmp) {
                for i in 0..c.pags.len() {
                    let _ = pagina(&c, i);
                }
            }
        }
        // bytes trocados ao acaso: qualquer resposta serve, menos cair
        for n in ["normal.cbr", "solido.cbr"] {
            let b = std::fs::read(d.join(n)).unwrap();
            for k in 0..60 {
                let mut x = b.clone();
                for j in 0..6 {
                    let i = (k * 7919 + j * 104_729) % x.len();
                    x[i.max(8)] ^= (k * 31 + j * 17 + 1) as u8;
                }
                let p = d.join("ruim.cbr");
                std::fs::write(&p, &x).unwrap();
                if let Ok(c) = abre(&p, &tmp) {
                    for i in 0..c.pags.len().min(3) {
                        let _ = pagina(&c, i);
                    }
                }
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zip_de_todo_jeito() {
        use std::io::Write;
        use zip::{write::SimpleFileOptions, CompressionMethod::*};
        let d = caixa("zip");
        for (n, m) in [("a.cbz", Stored), ("b.cbz", Deflated), ("c.cbr", Bzip2), ("d.cbz", Zstd)] {
            let mut z = zip::ZipWriter::new(std::fs::File::create(d.join(n)).unwrap());
            for i in (1..=12u8).rev() {
                z.start_file(format!("Cap 1/pág {i}.jpg"), SimpleFileOptions::default().compression_method(m)).unwrap();
                z.write_all(&vec![i; 30_000 + i as usize * 7]).unwrap();
            }
            z.start_file("__MACOSX/Cap 1/._1.jpg", SimpleFileOptions::default()).unwrap();
            z.finish().unwrap();
            confere(&abre(&d.join(n), &d).unwrap());
        }
        confere(&abre(&d.join("x/Cap 1"), &d).unwrap());
        for (b, t) in [(&b"%PDF-1.7 aaa"[..], "PDF"), (&[0x37, 0x7a, 0xbc, 0xaf, 0x27, 0x1c, 0, 4][..], "7-Zip"), (&b"<html>"[..], "download"), (&b""[..], "download")] {
            std::fs::write(d.join("z.cbz"), b).unwrap();
            assert!(abre(&d.join("z.cbz"), &d).err().unwrap().contains(t));
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
