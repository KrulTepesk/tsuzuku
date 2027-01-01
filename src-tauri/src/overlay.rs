//! O overlay: uma barra por cima do jogo, que abre e fecha na tecla que a pessoa escolher.
//! E uma janela comum do Windows por cima das outras: nada entra no jogo.
use crate::{db, e, local, peso, player, reader, sys, App, R};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, AtomicU64, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const TECLA: &str = "Alt+F7";
/// Os cartoes, com a folga ate a borda da tela.
const LARGURA: f64 = 456.0;
/// Quanto da altura a barra pode usar: o minimapa, embaixo, continua a vista.
const ALTURA: f64 = 0.75;

/// Esta na tela agora.
static ABERTO: AtomicBool = AtomicBool::new(false);
/// O painel completo, e nao so a barra.
static PAINEL: AtomicBool = AtomicBool::new(false);
/// O jogo que estava na frente: recebe o teclado de volta.
static ANTES: AtomicIsize = AtomicIsize::new(0);
/// Cada abertura tem um numero, para a limpeza atrasada nao fechar a errada.
static VEZ: AtomicU64 = AtomicU64::new(0);
/// Onde a tela do jogo fica: x, y, largura, altura, escala.
static TELA: Mutex<(i32, i32, i32, i32, f64)> = Mutex::new((0, 0, 1280, 720, 1.0));

/// O que a pessoa abriu pelo overlay e fica por cima do jogo: capitulo, episodio ou clipe.
#[derive(Clone)]
struct Junto {
    janela: &'static str,
    titulo: String,
    alfa: u8,
    canto: bool,
}
static JUNTO: Mutex<Option<Junto>> = Mutex::new(None);
/// Os videos que a tela do overlay pode tocar.
static VIDEOS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);

fn janela(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("overlay")
}

/// O atalho: abre se esta fechado, fecha se esta aberto.
pub fn alterna(app: &AppHandle) {
    // segurar a tecla repete o aviso: nao pode ficar piscando
    static ULT: AtomicI64 = AtomicI64::new(0);
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |x| x.as_millis() as i64);
    if t - ULT.swap(t, SeqCst) < 250 {
        return;
    }
    if ABERTO.load(SeqCst) { fecha(app) } else { abre(app) }
}

fn lugar(w: &WebviewWindow) {
    let (x, y, l, a, k) = *TELA.lock().unwrap();
    // a barra fica no alto, a direita; o painel, na tela toda
    let (px, pl, pa) = if PAINEL.load(SeqCst) { (x, l, a) } else { let b = ((LARGURA * k) as i32).min(l); (x + l - b, b, (a as f64 * ALTURA) as i32) };
    let _ = w.set_position(PhysicalPosition::new(px, y));
    let _ = w.set_size(PhysicalSize::new(pl as u32, pa as u32));
}

pub fn abre(app: &AppHandle) {
    let _t = peso::faz("abrir o overlay");
    let (h, m) = sys::janela_da_frente();
    anota(app, format!("overlay: abre, tela {}", sys::modo_da_tela()));
    let m = m.or_else(|| app.primary_monitor().ok().flatten().map(|m| (m.position().x, m.position().y, m.size().width as i32, m.size().height as i32, m.scale_factor())));
    if let Some(m) = m {
        *TELA.lock().unwrap() = m;
    }
    ANTES.store(h, SeqCst);
    VEZ.fetch_add(1, SeqCst);
    PAINEL.store(false, SeqCst);
    ABERTO.store(true, SeqCst);
    if let Some(w) = janela(app) {
        lugar(&w);
        let _ = app.emit_to("overlay", "ov_abre", ());
        mostra(app, &w);
        return;
    }
    // so aparece quando a pagina disser que esta pronta: sem clarao no meio do jogo
    let r = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("overlay.html".into())).title("Overlay do Tsuzuku")
        .decorations(false).resizable(false).always_on_top(true).skip_taskbar(true).shadow(false).transparent(cfg!(windows)).visible(false).focused(false).build();
    match r {
        Ok(w) => lugar(&w),
        Err(_) => ABERTO.store(false, SeqCst),
    }
}

fn mostra(app: &AppHandle, w: &WebviewWindow) {
    let j = JUNTO.lock().unwrap().clone();
    if let Some(x) = j.and_then(|j| app.get_webview_window(j.janela)) {
        let _ = x.show();
    }
    let _ = (w.show(), w.set_always_on_top(true));
    sys::por_cima(w);
    let _ = w.set_focus();
    // o jogo pode voltar para cima logo depois: confere e insiste
    let (h, w, vez) = (app.clone(), w.clone(), VEZ.load(SeqCst));
    std::thread::spawn(move || {
        for n in 0..4 {
            std::thread::sleep(Duration::from_millis(250));
            if VEZ.load(SeqCst) != vez || !ABERTO.load(SeqCst) {
                return;
            }
            if JUNTO.lock().unwrap().is_none() {
                sys::por_cima(&w);
            }
            if n == 3 {
                anota(&h, format!("overlay: {}", sys::retrato(&w, ANTES.load(SeqCst))));
            }
        }
    });
}

/// Uma linha no relatorio da gravacao: se a tela nao aparecer, da para saber por que.
pub fn anota(app: &AppHandle, t: String) {
    use std::io::Write;
    if cfg!(windows) {
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(app.state::<App>().dir.join("gravacao.txt")) {
            let _ = f.write_all(format!("{} {t}\n", crate::grava::hora()).as_bytes());
        }
    }
}

pub fn fecha(app: &AppHandle) {
    if !ABERTO.swap(false, SeqCst) {
        return;
    }
    let vez = VEZ.load(SeqCst);
    let _ = app.emit_to("overlay", "ov_fecha", ());
    if let Some(w) = janela(app) {
        let _ = w.hide();
    }
    // o que foi preso no canto continua por cima do jogo
    let j = JUNTO.lock().unwrap().clone();
    if let Some(w) = j.filter(|j| !j.canto).and_then(|j| app.get_webview_window(j.janela)) {
        let _ = w.hide();
    }
    sys::volta_para(ANTES.load(SeqCst));
    // logo depois pode ser que a pessoa abra de novo; se nao, a memoria volta para o jogo
    let h = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(if std::env::var("TG_AUTOTESTE").is_ok() { 6 } else { 25 }));
        if VEZ.load(SeqCst) == vez && !ABERTO.load(SeqCst) {
            if let Some(w) = janela(&h) {
                let _ = w.destroy();
            }
            VIDEOS.lock().unwrap().clear();
        }
    });
}

/// A pagina terminou de se desenhar.
#[tauri::command]
pub async fn ov_pronto(app: AppHandle) {
    if let (true, Some(w)) = (ABERTO.load(SeqCst), janela(&app)) {
        lugar(&w);
        mostra(&app, &w);
    }
}

#[tauri::command]
pub async fn ov_fecha(app: AppHandle) {
    fecha(&app)
}

#[tauri::command]
pub async fn ov_abre(app: AppHandle) {
    if !ABERTO.load(SeqCst) {
        abre(&app)
    }
}

/// Barra ou painel completo.
#[tauri::command]
pub async fn ov_painel(app: AppHandle, sim: bool) {
    PAINEL.store(sim, SeqCst);
    if let Some(w) = janela(&app) {
        lugar(&w);
        let _ = w.set_focus();
    }
}

/// Poe a janela que abriu por cima do jogo, ao lado da barra ou no canto.
fn poe(app: &AppHandle, j: &Junto) -> R<()> {
    let w = app.get_webview_window(j.janela).ok_or("A janela não abriu.")?;
    let (x, y, l, a, k) = *TELA.lock().unwrap();
    let p = |v: f64| (v * k) as i32;
    let livre = (x, l - p(LARGURA)); // o que sobra a esquerda da barra
    let video = j.janela == "player";
    let (tl, ta) = match (j.canto, video) {
        // em cima, a esquerda: nao tapa a barra nem o minimapa
        (true, true) => (p(480.0).min(l / 2), p(300.0).min(a / 2)),
        (true, false) => (p(430.0).min(l / 2), p(620.0).min(a * 6 / 10)),
        (false, true) => { let t = (livre.1 * 9 / 10).min(p(1200.0)); (t, (t * 9 / 16 + p(32.0)).min(a * 9 / 10)) }
        (false, false) => ((livre.1 * 9 / 10).min(p(760.0)), a * 94 / 100),
    };
    let _ = w.unminimize();
    let _ = w.set_min_size(None::<PhysicalSize<u32>>);
    let _ = w.set_size(PhysicalSize::new(tl.max(300) as u32, ta.max(200) as u32));
    let _ = w.set_position(if j.canto { PhysicalPosition::new(x + p(16.0), y + p(16.0)) } else { PhysicalPosition::new(livre.0 + (livre.1 - tl) / 2, y + (a - ta) / 2) });
    let _ = (w.set_always_on_top(true), w.show());
    sys::transparente(&w, j.alfa);
    Ok(())
}

fn junta(app: &AppHandle, janela: &'static str, titulo: String) -> R<()> {
    // o anterior, se for outro, deixa de ficar por cima
    let velho = JUNTO.lock().unwrap().take();
    if let Some(w) = velho.filter(|v| v.janela != janela).and_then(|v| app.get_webview_window(v.janela)) {
        let _ = w.close();
    }
    let j = Junto { janela, titulo, alfa: 100, canto: false };
    poe(app, &j)?;
    *JUNTO.lock().unwrap() = Some(j);
    // o painel sai da frente do que acabou de abrir, e a barra continua por cima da barra de tarefas
    if let Some(w) = self::janela(app) {
        if PAINEL.swap(false, SeqCst) {
            lugar(&w);
        }
        let _ = (w.set_always_on_top(false), w.set_always_on_top(true));
    }
    let _ = app.emit_to("overlay", "ov_junto", estado(app));
    Ok(())
}

fn estado(app: &AppHandle) -> Value {
    let mut g = JUNTO.lock().unwrap();
    if g.as_ref().is_some_and(|j| app.get_webview_window(j.janela).is_none()) {
        *g = None; // a pessoa fechou no X
    }
    g.as_ref().map_or(Value::Null, |j| json!({"titulo": j.titulo, "transparencia": 100 - j.alfa, "canto": j.canto, "video": j.janela == "player"}))
}

#[tauri::command]
pub async fn ov_junto(app: AppHandle) -> Value {
    estado(&app)
}

/// Transparencia (0 a 80), preso no canto, ou fechar.
#[tauri::command]
pub async fn ov_junto_muda(app: AppHandle, transparencia: Option<u8>, canto: Option<bool>, fechar: bool) -> R<Value> {
    let Some(mut j) = JUNTO.lock().unwrap().clone() else { return Ok(Value::Null) };
    if fechar {
        *JUNTO.lock().unwrap() = None;
        if let Some(w) = app.get_webview_window(j.janela) {
            let _ = w.close();
        }
        return Ok(Value::Null);
    }
    if let Some(t) = transparencia {
        j.alfa = 100 - t.min(80);
        if let Some(w) = app.get_webview_window(j.janela) {
            sys::transparente(&w, j.alfa);
        }
    }
    let mudou = canto.is_some_and(|c| c != j.canto);
    j.canto = canto.unwrap_or(j.canto);
    if mudou {
        poe(&app, &j)?;
    }
    let vai = mudou && j.canto;
    *JUNTO.lock().unwrap() = Some(j);
    if vai {
        fecha(&app); // prendeu no canto: volta para o jogo
    }
    Ok(estado(&app))
}

/// Continua uma obra por cima do jogo. Devolve `false` se foi para o navegador.
#[tauri::command]
pub async fn ov_continua(app: AppHandle, s: State<'_, App>, id: i64) -> R<bool> {
    let a = s.inner().clone();
    crate::bg(move || {
        let (kind, titulo, link, loc): (String, String, String, bool) = a.db.lock().unwrap()
            .query_row("SELECT kind, title, COALESCE(link,''), COALESCE(local,'')<>'' FROM items WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(|_| "Essa obra saiu da estante.")?;
        let ler = matches!(kind.as_str(), "manga" | "manhua" | "manhwa" | "novel");
        if loc {
            crate::abre_obra(&app, &a, id, None)?;
            let j = if !ler { "player" } else if kind == "novel" { "novelpc" } else { "mangapc" };
            return junta(&app, j, titulo).map(|_| true);
        }
        if ler {
            reader::open(&app, &a, id, link.is_empty())?;
            return junta(&app, "leitor", titulo).map(|_| true);
        }
        if !link.starts_with("http") {
            return Err("Coloque na ficha o link de onde você assiste.".into());
        }
        sys::open(&link);
        fecha(&app);
        Ok(false)
    })
    .await
}

/// Abre um clipe ja no painel de cortar, por cima do jogo.
#[tauri::command]
pub async fn ov_corta(app: AppHandle, path: String, nome: String, jogo: String) -> R<()> {
    crate::bg(move || {
        crate::CORTAR.store(true, SeqCst);
        player::abre(&app, player::Fila { titulo: jogo, videos: vec![json!({"path": path, "nome": nome})], ..Default::default() })?;
        junta(&app, "player", nome)
    })
    .await
}

/// O endereco para a tela do overlay tocar um clipe da pasta de clipes.
#[tauri::command]
pub async fn ov_video(app: AppHandle, s: State<'_, App>, path: String) -> R<String> {
    let a = s.inner().clone();
    crate::bg(move || {
        let p = PathBuf::from(&path);
        let v = crate::videos_dir(&app);
        let f = local::fontes(&a.db.lock().unwrap(), v.clone());
        // so o que ja aparece na aba Clipes
        if !local::is_video(&p) || !local::clipes(&f, v).iter().any(|c| c["path"] == path) {
            return Err("Esse clipe não está mais na pasta.".into());
        }
        let mut l = VIDEOS.lock().unwrap();
        let n = l.iter().position(|x| *x == p).unwrap_or_else(|| { l.push(p); l.len() - 1 });
        Ok(if cfg!(windows) { format!("http://video.localhost/{n}") } else { format!("video://localhost/{n}") })
    })
    .await
}

/// Responde em pedacos, como o navegador pede: nunca o arquivo inteiro na memoria.
pub fn video(caminho: &str, faixa: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let nada = |c: u16| tauri::http::Response::builder().status(c).body(vec![]).unwrap();
    let p = caminho.trim_matches('/').parse::<usize>().ok().and_then(|n| VIDEOS.lock().unwrap().get(n).cloned());
    let Some(mut f) = p.and_then(|p| std::fs::File::open(p).ok()) else { return nada(404) };
    let Ok(tam) = f.metadata().map(|m| m.len()) else { return nada(404) };
    let Some((de, ate)) = trecho(faixa, tam) else { return nada(416) };
    let mut b = vec![0; (ate - de + 1) as usize];
    if f.seek(SeekFrom::Start(de)).is_err() || f.read_exact(&mut b).is_err() {
        return nada(404);
    }
    tauri::http::Response::builder().status(206).header("Content-Type", "video/mp4").header("Accept-Ranges", "bytes").header("Cache-Control", "no-store")
        .header("Content-Range", format!("bytes {de}-{ate}/{tam}")).body(b).unwrap()
}

/// O pedaco pedido (primeiro e ultimo byte), de no maximo 2 MB.
fn trecho(faixa: Option<&str>, tam: u64) -> Option<(u64, u64)> {
    const MAX: u64 = 2 << 20;
    let (a, b) = faixa.and_then(|f| f.strip_prefix("bytes=")).and_then(|f| f.split(',').next()).and_then(|f| f.trim().split_once('-')).unwrap_or(("0", ""));
    let (de, ate) = match (a.parse::<u64>(), b.parse::<u64>()) {
        (Ok(a), Ok(b)) => (a, b),
        (Ok(a), _) => (a, tam.saturating_sub(1)),
        (_, Ok(n)) => (tam.saturating_sub(n), tam.saturating_sub(1)),
        _ => return None,
    };
    (de < tam && ate >= de).then(|| (de, ate.min(tam - 1).min(de + MAX - 1)))
}

/// As cores, a moldura e a letra do aviso em cada visual (as mesmas de `ui/v/`).
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Cara {
    pub fundo: u32,
    pub tinta: u32,
    pub mudo: u32,
    pub cor: u32,
    pub linha: u32,
    pub raio: f64,
    pub borda: (f64, u32),
    pub fam: &'static str,
    pub tam: f64,
    pub alta: bool,
    pub cinza: bool,
    pub letra: &'static [u8],
}
macro_rules! cara {
    ($f:literal, $t:literal, $m:literal, $c:literal, $l:literal, $r:literal, $b:expr, $n:literal, $tam:literal, $al:literal, $ci:literal) => {
        Cara { fundo: $f, tinta: $t, mudo: $m, cor: $c, linha: $l, raio: $r, borda: $b, fam: concat!("Tsuzuku ", $n), tam: $tam, alta: $al, cinza: $ci, letra: include_bytes!(concat!("../letras/", $n, ".ttf")) }
    };
}
static CARAS: [(&str, Cara); 11] = [
    ("", cara!(0x14161c, 0xf3efe4, 0xa3a7b3, 0xff5347, 0x343945, 10.0, (0.0, 0), "manga", 20.0, false, false)),
    ("cinema", cara!(0x170f2e, 0xfff4e2, 0xc9bddc, 0xff5347, 0x3f3166, 16.0, (0.0, 0), "cinema", 26.0, false, false)),
    ("vitrine", cara!(0x120b2b, 0xffffff, 0xc9bfe4, 0xffd98f, 0x44367c, 18.0, (0.0, 0), "vitrine", 23.0, false, false)),
    ("rpg", cara!(0x1c2a8c, 0xffffff, 0xc9d3ff, 0xffe15a, 0x0a0f3a, 0.0, (4.0, 0xffffff), "rpg", 30.0, false, false)),
    ("ceu", cara!(0x1c1742, 0xffffff, 0xd9d3ec, 0xffd3a0, 0x5a5391, 24.0, (0.0, 0), "ceu", 22.0, false, false)),
    ("comando", cara!(0x0a0602, 0xffe9d1, 0xdcab75, 0xff8c1a, 0x6b3f10, 0.0, (2.0, 0xff8c1a), "comando", 27.0, true, false)),
    ("manga", cara!(0xffffff, 0x0b0b0c, 0x4a4a50, 0xc40025, 0xd8d8dc, 0.0, (4.0, 0x0b0b0c), "manga", 20.0, false, true)),
    ("blocos", cara!(0x3d3bf3, 0xffffff, 0xe4e3ff, 0xffe14a, 0x5e5cf7, 24.0, (0.0, 0), "blocos", 20.0, false, false)),
    ("neon", cara!(0x061019, 0xffffff, 0xc3d5da, 0xffc24a, 0x2a5868, 13.0, (3.0, 0xff5a4d), "neon", 25.0, false, false)),
    ("estante", cara!(0x234a40, 0xfff3de, 0xd3dfce, 0xf0b53c, 0x477c6d, 6.0, (0.0, 0), "estante", 24.0, false, false)),
    ("caderno", cara!(0xfbfcff, 0x1d2333, 0x4b5264, 0xf0705f, 0xa9bcdd, 3.0, (0.0, 0), "caderno", 29.0, false, false)),
];
fn cara(v: &str) -> &'static Cara {
    CARAS.iter().find(|c| c.0 == v).map_or(&CARAS[0].1, |c| &c.1)
}

/// Salvou um clipe: um aviso pequeno por cima do jogo, sem tomar a frente.
pub fn avisa(a: &App, titulo: &str, texto: &str, video: &str) {
    let (quer, v) = { let c = a.db.lock().unwrap(); (db::setting(&c, "ov_aviso").as_deref() != Some("0"), db::setting(&c, "visual").unwrap_or_default()) };
    if quer && !ABERTO.load(SeqCst) {
        // o que esta preso no canto fica a esquerda: ai o aviso vai para o outro lado
        sys::avisinho(titulo, texto, video, cara(&v), JUNTO.lock().unwrap().is_some());
    }
}

/// Troca a tecla. Vazio desliga o overlay.
#[tauri::command]
pub async fn ov_tecla(app: AppHandle, s: State<'_, App>, k: String) -> R<()> {
    if !k.is_empty() && k.parse::<tauri_plugin_global_shortcut::Shortcut>().is_err() {
        return Err("O Windows não deixa usar essa tecla. Escolha outra.".into());
    }
    if k.is_empty() {
        fecha(&app);
    }
    crate::troca_tecla(&app, &s, "ov_tecla", &k).map_err(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cada_visual_tem_a_sua_cara() {
        for (v, c) in &CARAS {
            assert!(c.letra.starts_with(&[0, 1, 0, 0]) && std::ptr::eq(cara(v), c), "{v}");
        }
        assert!(cara("rpg").fam == "Tsuzuku rpg" && cara("nada").cor == cara("").cor);
    }
    #[test]
    fn pedacos_do_video() {
        let m = 2u64 << 20;
        assert_eq!(trecho(None, 100), Some((0, 99)));
        assert_eq!(trecho(Some("bytes=0-"), 10 * m), Some((0, m - 1)));
        assert_eq!(trecho(Some("bytes=50-60"), 100), Some((50, 60)));
        assert_eq!(trecho(Some("bytes=50-600"), 100), Some((50, 99)));
        assert_eq!(trecho(Some("bytes=-10"), 100), Some((90, 99)));
        assert!(trecho(Some("bytes=100-"), 100).is_none() && trecho(None, 0).is_none());
    }
    #[test]
    fn teclas_que_a_tela_manda() {
        for k in ["Alt+F7", "F6", "Insert", "Backquote", "Ctrl+Shift+KeyT", "Alt+Digit1", "Numpad0", "NumpadAdd", "PageUp", "Pause", "Shift+Tab", "Ctrl+Alt+BracketLeft", "ScrollLock", "Home", "F13"] {
            assert!(k.parse::<tauri_plugin_global_shortcut::Shortcut>().is_ok(), "{k}");
        }
    }
}
