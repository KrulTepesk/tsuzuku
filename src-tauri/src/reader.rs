//! Leitor: abre o site de manga ou manhua dentro do app, sem pop-up, e salva o capitulo.
use crate::{db, mal, mangadex, watch, App};
use serde_json::json;
use std::sync::Mutex;
use tauri::{webview::NewWindowResponse, AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder};

#[derive(Default)]
pub struct Reader(pub Mutex<Option<Open>>);

pub struct Open {
    pub item: i64,
    title: String,
    page: String,
    chapter: Option<f64>,
    secs: f64,
    done: bool,
    /// lendo no MangaDex: qual obra, e se este e o link de sempre
    md: Option<String>,
    meu: bool,
}

/// "www.site.com.br" -> "site.com.br"
fn site(u: &Url) -> String {
    let h = u.host_str().unwrap_or("").to_lowercase();
    let p: Vec<&str> = h.split('.').collect();
    let n = if p.len() > 2 && p[p.len() - 1].len() == 2 && ["com", "net", "org", "co", "gov", "edu", "blog", "art"].contains(&p[p.len() - 2]) { 3 } else { 2 };
    p[p.len().saturating_sub(n)..].join(".")
}

fn may_go(from: &Url, to: &Url) -> bool {
    matches!(to.scheme(), "http" | "https") && site(from) == site(to) || to.as_str() == "about:blank"
}

/// `md`: ler no MangaDex, mesmo que o link da ficha seja de outro site.
pub fn open(app: &AppHandle, a: &App, id: i64, md: bool) -> Result<(), String> {
    let (title, ultimo, link, parou): (String, Option<String>, Option<String>, f64) = a.db.lock().unwrap()
        .query_row("SELECT title, last_url, link, COALESCE(progress,0) FROM items WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(|_| "Essa obra saiu da estante.")?;
    let meu = link.as_deref().is_none_or(|l| l.is_empty() || mangadex::obra_do_link(l).is_some());
    let obra = if md || link.is_some() && meu {
        let m = mangadex::codigo(&a.db, id)?;
        if m.is_none() && md {
            return Err("Não achei essa obra no MangaDex.".into());
        }
        m
    } else {
        None
    };
    let alvo = match &obra {
        Some(m) => {
            let l = mangadex::linguas(&a.db.lock().unwrap());
            Some(mangadex::onde_ler(m, parou, l))
        }
        None => ultimo.or(link),
    };
    let url: Url = alvo.unwrap_or_default().parse().map_err(|_| "Coloque na ficha o link de onde você lê.")?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Esse link não é de um site.".into());
    }
    if let Some(w) = app.get_webview_window("leitor") {
        let _ = w.destroy();
        for _ in 0..40 {
            if app.get_webview_window("leitor").is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    *app.state::<Reader>().0.lock().unwrap() = Some(Open { item: id, title: title.clone(), page: title.clone(), chapter: None, secs: 0.0, done: false, md: obra, meu });
    let (base, base2, h) = (url.clone(), url.clone(), app.clone());
    WebviewWindowBuilder::new(app, "leitor", WebviewUrl::External(url))
        .title(format!("{title} - Tsuzuku"))
        .inner_size(1000.0, 900.0)
        .min_inner_size(420.0, 480.0)
        .center()
        .initialization_script(include_str!("leitor.js"))
        // anuncio que tenta levar para outro site nao passa
        .on_navigation(move |u| may_go(&base, u))
        // pop-up: nunca abre; se for do proprio site, segue na mesma janela
        .on_new_window(move |u, _| {
            if may_go(&base2, &u) && u.as_str() != "about:blank" {
                let h = h.clone();
                std::thread::spawn(move || if let Some(w) = h.get_webview_window("leitor") { let _ = w.navigate(u); });
            }
            NewWindowResponse::Deny
        })
        .on_download(|_, _| false)
        .on_document_title_changed(|w, t| {
            if let Some(o) = w.state::<Reader>().0.lock().unwrap().as_mut() {
                o.page = t;
            }
        })
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Obra e capitulo abertos agora.
pub fn lendo(app: &AppHandle) -> Option<(i64, Option<f64>)> {
    app.state::<Reader>().0.lock().unwrap().as_ref().map(|o| (o.item, o.chapter))
}

/// Chamado a cada poucos segundos: depois de 30 s num capitulo, salva.
pub fn tick(app: &AppHandle, a: &App, dt: f64) {
    let Some(w) = app.get_webview_window("leitor") else { return };
    let Ok(u) = w.url() else { return };
    let st = app.state::<Reader>();
    let mut g = st.0.lock().unwrap();
    let Some(o) = g.as_mut() else { return };
    let ch = match (&o.md, mangadex::capitulo_do_link(u.as_str())) {
        // so vale capitulo desta obra: la dentro da para abrir outra
        (Some(m), Some(c)) => mangadex::numero(c).filter(|x| x.1 == *m).map(|x| x.0),
        (Some(_), None) => None,
        _ => watch::chapter(u.as_str(), &o.page),
    };
    if ch != o.chapter {
        (o.chapter, o.secs, o.done) = (ch, 0.0, false);
    }
    let Some(n) = ch.filter(|_| !o.done) else { return };
    o.secs += dt.min(10.0);
    let min = std::env::var("TG_TESTE_SEG").ok().and_then(|x| x.parse().ok()).unwrap_or(30.0);
    if o.secs < min {
        return;
    }
    o.done = true;
    let (id, title, guarda) = (o.item, o.title.clone(), o.md.is_none() || o.meu);
    drop(g);
    let c = a.db.lock().unwrap();
    if guarda {
        let _ = c.execute("UPDATE items SET last_url=?2 WHERE id=?1", rusqlite::params![id, u.as_str()]);
    }
    let p: f64 = c.query_row("SELECT progress FROM items WHERE id=?1", [id], |r| r.get(0)).unwrap_or(f64::MAX);
    let salvo = n > p && db::mark(&c, id, 1, n).is_ok();
    if salvo {
        mal::enqueue(&c, id);
    }
    drop(c);
    let _ = w.set_title(&format!("{title} - cap. {n}{} - Tsuzuku", if salvo { " salvo" } else { "" }));
    let _ = app.emit("changed", ());
    if salvo {
        let _ = app.emit("marquei", json!({"title": title, "num": n, "kind": "manga"}));
    }
}

#[cfg(test)]
#[test]
fn so_o_mesmo_site() {
    let u = |s: &str| s.parse::<Url>().unwrap();
    let a = u("https://www.site.com.br/manga/x");
    assert!(may_go(&a, &u("https://img.site.com.br/1")) && may_go(&a, &u("http://site.com.br/")));
    assert!(!may_go(&a, &u("https://outro.com.br/")) && !may_go(&a, &u("https://ads.com/?site.com.br")) && !may_go(&a, &u("file:///c:/x")));
    assert!(!may_go(&u("https://mangadex.org/x"), &u("https://evil.org/")));
}
