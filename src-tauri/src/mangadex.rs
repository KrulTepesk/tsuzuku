//! MangaDex: obras que o AniList nao tem, nome em portugues, autor, capitulos por idioma e o endereco para ler no site.
//! So le dados publicos. As paginas dos capitulos ficam no site deles, que da o credito aos grupos.
use crate::{api, db, extras, ext, App};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

fn site() -> String {
    api::base("TG_MD_SITE", "https://mangadex.org")
}

fn pede(caminho: &str, q: &[(&str, &str)]) -> Result<Value, String> {
    let mut r = api::agent().get(&format!("{}{caminho}", api::base("TG_MANGADEX", "https://api.mangadex.org")));
    for (k, v) in q {
        r = r.query(k, v);
    }
    api::done("MangaDex", r.call())
}

/// O codigo de uma obra ou capitulo, conferido: ele vai no endereco.
fn uuid(s: &str) -> Option<&str> {
    Some(s).filter(|s| s.len() == 36 && s.bytes().enumerate().all(|(i, b)| if [8, 13, 18, 23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() }))
}

fn do_site(u: &str) -> Option<&str> {
    u.strip_prefix("https://www.mangadex.org").or(u.strip_prefix(site().as_str()))?.strip_prefix('/')
}

/// "https://mangadex.org/title/<codigo>/nome" -> codigo
pub fn obra_do_link(u: &str) -> Option<&str> {
    uuid(do_site(u)?.strip_prefix("title/")?.get(..36)?)
}

pub fn capitulo_do_link(u: &str) -> Option<&str> {
    uuid(do_site(u)?.strip_prefix("chapter/")?.get(..36)?)
}

pub fn pagina(md: &str) -> String {
    format!("{}/title/{md}", site())
}

/// Os idiomas que a pessoa quer: portugues sempre, ingles se ela deixar.
pub fn linguas(c: &Connection) -> &'static [&'static str] {
    if db::setting(c, "md_lingua").as_deref() == Some("pt") { &["pt-br"] } else { &["pt-br", "en"] }
}

fn nomes(m: &Value) -> Vec<(&str, &str)> {
    let a = &m["attributes"];
    std::iter::once(&a["title"]).chain(a["altTitles"].as_array().into_iter().flatten())
        .filter_map(|t| t.as_object()).flatten().filter_map(|(l, t)| Some((l.as_str(), t.as_str()?.trim()))).filter(|x| !x.1.is_empty()).collect()
}

pub fn nome_br(m: &Value) -> Option<String> {
    nomes(m).into_iter().find(|x| x.0 == "pt-br").map(|x| x.1.to_string())
}

fn anilist_de(m: &Value) -> Option<i64> {
    m["attributes"]["links"]["al"].as_str()?.parse().ok()
}

fn autores(m: &Value) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for r in m["relationships"].as_array().into_iter().flatten().filter(|r| r["type"] == "author" || r["type"] == "artist") {
        // "Chugong (추공)": o nome original nao cabe na linha
        let n = r["attributes"]["name"].as_str().unwrap_or("").split(" (").next().unwrap_or("").trim().to_string();
        if !n.is_empty() && !v.contains(&n) {
            v.push(n);
        }
    }
    v
}

fn generos(m: &Value) -> Vec<&str> {
    m["attributes"]["tags"].as_array().into_iter().flatten().filter(|t| t["attributes"]["group"] == "genre").filter_map(|t| t["attributes"]["name"]["en"].as_str()).collect()
}

/// Uma obra que so existe la, no formato da estante.
fn da_obra(m: &Value) -> Option<Value> {
    let (id, a, n) = (uuid(m["id"].as_str()?)?, &m["attributes"], nomes(m));
    let acha = |l: &str| n.iter().find(|x| x.0 == l).map(|x| x.1);
    let title = acha("en").or(n.first().map(|x| x.1))?;
    let kind = match a["originalLanguage"].as_str().unwrap_or("") { "zh" | "zh-hk" => "manhua", "ko" => "manhwa", _ => "manga" };
    let alt = ["ko-ro", "zh-ro", "ja-ro"].iter().find_map(|l| acha(l)).filter(|x| *x != title);
    let capa = m["relationships"].as_array().into_iter().flatten().find(|r| r["type"] == "cover_art").and_then(|r| r["attributes"]["fileName"].as_str())
        .map(|f| format!("https://uploads.mangadex.org/covers/{id}/{f}.512.jpg"));
    Some(json!({"kind": kind, "title": title, "alt": alt, "nome_pt": acha("pt-br").filter(|x| api::norm(x) != api::norm(title)), "cover": capa, "genres": generos(m),
        "total": a["lastChapter"].as_str().and_then(|c| c.parse::<f64>().ok()).filter(|_| a["status"] == "completed"),
        "source": "mangadex", "source_id": id, "info": pagina(id), "mal_id": a["links"]["mal"].as_str()}))
}

/// Todas as palavras procuradas aparecem num dos nomes da obra?
fn serve(m: &Value, q: &str) -> bool {
    let q = ext::norm(q);
    let ps: Vec<&str> = q.split(' ').filter(|p| !p.is_empty()).collect();
    !ps.is_empty() && nomes(m).iter().any(|(_, t)| {
        let t = ext::norm(t);
        let t: Vec<&str> = t.split(' ').collect();
        ps.iter().all(|p| t.iter().any(|x| x.starts_with(p)))
    })
}

/// Procura pelo nome, tambem em portugues. Se a obra existe no AniList, ela vem de la, com os avisos de sempre.
pub fn procura(q: &str) -> Result<Vec<Value>, String> {
    let r = pede("/manga", &[("title", q), ("limit", "12"), ("order[relevance]", "desc"), ("includes[]", "cover_art"), ("includes[]", "author"), ("contentRating[]", "safe"), ("contentRating[]", "suggestive")])?;
    let l: Vec<&Value> = r["data"].as_array().into_iter().flatten().filter(|m| serve(m, q)).take(8).collect();
    let ids: Vec<i64> = l.iter().filter_map(|m| anilist_de(m)).collect();
    let al = if ids.is_empty() { vec![] } else { api::anilist_por_id(&ids).unwrap_or_default() };
    let mut v: Vec<Value> = l.iter().filter_map(|m| {
        let i = anilist_de(m).map(|i| i.to_string());
        if let Some(x) = i.and_then(|i| al.iter().find(|x| x["source_id"] == i.as_str())) {
            let mut x = x.clone();
            x["nome_pt"] = json!(nome_br(m).filter(|n| api::norm(n) != api::norm(x["title"].as_str().unwrap_or(""))));
            return Some(x);
        }
        da_obra(m)
    }).collect();
    // o site nao deixa outra pagina mostrar as capas dele: o app baixa
    std::thread::scope(|s| {
        for x in v.iter_mut().filter(|x| x["source"] == "mangadex") {
            s.spawn(move || {
                let c = x["cover"].as_str().and_then(|u| extras::image_data(u).ok());
                x["cover"] = json!(c);
            });
        }
    });
    Ok(v)
}

/// Acha a obra conferindo o numero do AniList (titulo parecido nao basta).
pub fn acha(title: &str, alt: &str, anilist: &str) -> Result<Option<Value>, String> {
    for t in [alt, title] {
        if t.is_empty() {
            continue;
        }
        let r = pede("/manga", &[("title", t), ("limit", "20"), ("includes[]", "author")])?;
        if let Some(m) = r["data"].as_array().into_iter().flatten().find(|m| m["attributes"]["links"]["al"].as_str() == Some(anilist)) {
            return Ok(Some(m.clone()));
        }
    }
    Ok(None)
}

/// O ultimo capitulo que da para ler nesses idiomas, e quantos existem.
fn ultimo(md: &str, l: &[&str]) -> Result<Option<(api::Aired, i64)>, String> {
    let mut q = vec![("manga", md), ("limit", "1"), ("order[chapter]", "desc")];
    q.extend(l.iter().map(|x| ("translatedLanguage[]", *x)));
    let r = pede("/chapter", &q)?;
    let a = &r["data"][0]["attributes"];
    Ok(a["chapter"].as_str().and_then(|c| c.parse().ok()).map(|num| (api::Aired { id: md.into(), season: 1, num, at: a["readableAt"].as_str().and_then(api::iso).unwrap_or(0) }, r["total"].as_i64().unwrap_or(1))))
}

pub fn mais_novo(md: &str, l: &[&str]) -> Result<Option<api::Aired>, String> {
    Ok(ultimo(md, l)?.map(|x| x.0))
}

/// O capitulo seguinte ao que a pessoa parou, na lista de um idioma. Um buraco grande nao conta como seguinte.
fn seguinte(v: &Value, parou: f64) -> Option<(f64, String)> {
    let lista = |x: &Value| -> Vec<(String, Value)> {
        match x {
            Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            Value::Array(l) => l.iter().map(|v| (v["chapter"].as_str().unwrap_or("").to_string(), v.clone())).collect(),
            _ => vec![],
        }
    };
    lista(&v["volumes"]).iter().flat_map(|(_, vo)| lista(&vo["chapters"])).filter(|(_, c)| c["isUnavailable"] != true)
        .filter_map(|(n, c)| Some((n.parse::<f64>().ok()?, uuid(c["id"].as_str()?)?.to_string())))
        .filter(|(n, _)| (*n > parou || parou == 0.0) && *n <= parou.floor() + 1.5)
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Onde abrir para continuar: o proximo capitulo, ou a pagina da obra se ele nao estiver la.
pub fn onde_ler(md: &str, parou: f64, l: &[&str]) -> String {
    for g in l {
        let Ok(v) = pede(&format!("/manga/{md}/aggregate"), &[("translatedLanguage[]", g)]) else { break };
        if let Some((n, c)) = seguinte(&v, parou) {
            // capitulo que so existe no site da editora nao abre no leitor
            if pede(&format!("/chapter/{c}"), &[]).is_ok_and(|x| x["data"]["attributes"]["externalUrl"].is_null() && x["data"]["attributes"]["pages"].as_i64().unwrap_or(0) > 0) {
                CAPS.lock().unwrap().insert(c.clone(), Some((n, md.to_string())));
                return format!("{}/chapter/{c}/1", site());
            }
        }
    }
    pagina(md)
}

/// capitulo -> (numero, obra). None = perguntando.
type Caps = HashMap<String, Option<(f64, String)>>;
static CAPS: LazyLock<Mutex<Caps>> = LazyLock::new(Default::default);

/// O endereco de la nao diz o numero do capitulo: pergunta uma vez, sem parar o leitor.
pub fn numero(cap: &str) -> Option<(f64, String)> {
    let mut g = CAPS.lock().unwrap();
    if let Some(x) = g.get(cap) {
        return x.clone();
    }
    g.insert(cap.into(), None);
    let cap = cap.to_string();
    std::thread::spawn(move || {
        let r = pede(&format!("/chapter/{cap}"), &[]);
        let d = r.as_ref().map(|x| &x["data"]).unwrap_or(&Value::Null);
        let n = d["attributes"]["chapter"].as_str().and_then(|c| c.parse::<f64>().ok());
        let m = d["relationships"].as_array().into_iter().flatten().find(|r| r["type"] == "manga").and_then(|r| r["id"].as_str());
        if r.is_err() {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        let mut g = CAPS.lock().unwrap();
        match (n, m, r.is_err()) {
            (Some(n), Some(m), _) => { g.insert(cap, Some((n, m.into()))); }
            // sem internet: tenta de novo na proxima olhada
            (_, _, true) => { g.remove(&cap); }
            _ => {}
        }
    });
    None
}

/// O codigo da obra no MangaDex: o guardado, o do link, ou procura pelo AniList.
pub fn codigo(m: &Mutex<Connection>, id: i64) -> Result<Option<String>, String> {
    let l = db::rows(&m.lock().unwrap(), "SELECT title, alt, orig, link, source, source_id, md_id FROM items WHERE id=?1 AND kind IN ('manga','manhua','manhwa')", &[&id]).map_err(|e| e.to_string())?;
    let Some(i) = l.first() else { return Ok(None) };
    let s = |k: &str| i[k].as_str().unwrap_or("");
    if let Some(x) = uuid(s("md_id")).or(obra_do_link(s("link"))).or(uuid(s("source_id")).filter(|_| s("source") == "mangadex")) {
        return Ok(Some(x.into()));
    }
    if s("source") != "anilist" {
        return Ok(None);
    }
    let t = if s("orig").is_empty() { s("title") } else { s("orig") };
    let r = acha(t, s("alt"), s("source_id"))?;
    guarda(&m.lock().unwrap(), id, r.as_ref());
    Ok(r.and_then(|x| x["id"].as_str().map(String::from)))
}

/// Anota o codigo da obra e o nome brasileiro, que ajuda a busca e o reconhecimento.
pub fn guarda(c: &Connection, id: i64, m: Option<&Value>) {
    let cod = m.and_then(|m| uuid(m["id"].as_str()?)).unwrap_or("-");
    let _ = c.execute("UPDATE items SET md_id=?2, nome_pt=COALESCE(nome_pt,?3) WHERE id=?1", params![id, cod, m.and_then(nome_br)]);
}

/// Autor, situacao e ate onde vai em cada idioma, para a ficha.
pub fn dados(a: &App, id: i64) -> Result<Value, String> {
    let ja: Option<(String, i64)> = a.db.lock().unwrap().query_row("SELECT dados, ts FROM obras WHERE key=?1", [format!("md|{id}")], |r| Ok((r.get(0)?, r.get(1)?))).ok();
    let le = |x: &(String, i64)| serde_json::from_str::<Value>(&x.0).ok();
    if let Some(v) = ja.as_ref().filter(|x| x.1 > db::now() - 6 * 3600).and_then(le) {
        return Ok(v);
    }
    let busca = || -> Result<Value, String> {
        let Some(md) = codigo(&a.db, id)? else { return Ok(Value::Null) };
        let r = pede(&format!("/manga/{md}"), &[("includes[]", "author"), ("includes[]", "artist")])?;
        let m = &r["data"];
        let cap = |l: &str| ultimo(&md, &[l]).map(|x| x.map(|(c, n)| json!({"ate": c.num, "quantos": n, "em": c.at})));
        let (pt, en) = (cap("pt-br")?, cap("en")?);
        let g = generos(m);
        {
            let c = a.db.lock().unwrap();
            guarda(&c, id, Some(m));
            if !g.is_empty() {
                let _ = c.execute("UPDATE items SET genres=?2 WHERE id=?1 AND COALESCE(genres,'') IN ('','[]','null')", params![id, json!(g).to_string()]);
            }
        }
        let at = &m["attributes"];
        Ok(json!({"url": pagina(&md), "autores": autores(m), "situacao": at["status"], "ano": at["year"], "generos": g, "pt": nome_br(m), "br": pt, "en": en}))
    };
    match busca() {
        Ok(v) => {
            let _ = a.db.lock().unwrap().execute("INSERT OR REPLACE INTO obras(key,dados,ts) VALUES(?1,?2,?3)", params![format!("md|{id}"), v.to_string(), db::now()]);
            Ok(v)
        }
        Err(e) => ja.as_ref().and_then(le).ok_or(e),
    }
}

/// Mudou o idioma dos avisos: o que ja saiu e contado de novo, sem avisar do que e velho.
pub fn recomeca(c: &Connection) {
    let _ = c.execute_batch("DELETE FROM schedule WHERE item IN (SELECT id FROM items WHERE kind IN ('manga','manhua','manhwa') AND source IN ('anilist','mangadex'));
        UPDATE items SET latest=NULL WHERE kind IN ('manga','manhua','manhwa') AND source IN ('anilist','mangadex');");
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "4ada20eb-085a-491a-8c49-477ab42014d7";
    const B: &str = "94b81c2d-6642-489b-8343-2f2a6852c73f";

    #[test]
    fn enderecos() {
        assert_eq!(obra_do_link(&format!("https://mangadex.org/title/{A}/nome-da-obra")), Some(A));
        assert_eq!(capitulo_do_link(&format!("https://mangadex.org/chapter/{B}/7")), Some(B));
        for u in [format!("https://evil.org/title/{A}"), format!("http://mangadex.org/title/{A}"), "https://mangadex.org/title/1".into(), format!("https://mangadex.org.x.com/title/{A}")] {
            assert!(obra_do_link(&u).is_none() && capitulo_do_link(&u).is_none(), "{u}");
        }
    }

    #[test]
    fn obra_so_de_la() {
        let m = json!({"id": A, "attributes": {"title": {"en": "The Beginning After the End"}, "altTitles": [{"ko-ro": "Kkeut-i Anin Sijak"}, {"pt-br": "O começo depois do fim"}], "originalLanguage": "ko", "status": "ongoing", "lastChapter": "", "links": null,
            "tags": [{"attributes": {"group": "genre", "name": {"en": "Action"}}}, {"attributes": {"group": "theme", "name": {"en": "Magic"}}}]},
            "relationships": [{"type": "author", "attributes": {"name": "TurtleMe (터틀미)"}}, {"type": "artist", "attributes": {"name": "Fuyuki23"}}, {"type": "artist", "attributes": {"name": "TurtleMe (터틀미)"}}, {"type": "cover_art", "attributes": {"fileName": "x.jpg"}}]});
        let v = da_obra(&m).unwrap();
        assert!(v["kind"] == "manhwa" && v["title"] == "The Beginning After the End" && v["nome_pt"] == "O começo depois do fim" && v["alt"] == "Kkeut-i Anin Sijak" && v["total"].is_null() && v["genres"] == json!(["Action"]));
        assert_eq!(v["cover"], format!("https://uploads.mangadex.org/covers/{A}/x.jpg.512.jpg"));
        assert_eq!(autores(&m), ["TurtleMe", "Fuyuki23"]);
        assert!(serve(&m, "o começo depois do fim") && serve(&m, "comeco dep") && !serve(&m, "começo da prisão") && !serve(&m, ""));
    }

    #[test]
    fn proximo_capitulo() {
        let c = |n: &str| json!({"chapter": n, "id": A, "isUnavailable": false});
        let v = json!({"volumes": {"1": {"chapters": {"1": c("1"), "2": c("2"), "2.5": c("2.5"), "3": {"chapter": "3", "id": B, "isUnavailable": true}}}, "none": {"chapters": {"9": c("9")}}}});
        let s = |p: f64| seguinte(&v, p).map(|x| x.0);
        assert_eq!((s(0.0), s(1.0), s(2.0), s(2.5), s(8.0), s(9.0)), (Some(1.0), Some(2.0), Some(2.5), None, Some(9.0), None));
        // o site manda lista em vez de mapa quando os numeros comecam do zero, e uma lista vazia quando nao ha nada
        assert_eq!(seguinte(&json!({"volumes": {"none": {"chapters": [c("0"), c("1")]}}}), 0.0).unwrap().0, 0.0);
        assert!(seguinte(&json!({"volumes": []}), 3.0).is_none());
    }

    /// cargo test rede_mangadex -- --ignored --nocapture
    #[test]
    #[ignore]
    fn rede_mangadex() {
        for q in ["o começo depois do fim", "ataque dos titãs", "solo leveling", "o retorno do jogador congelado", "nano machine", "xqzwv"] {
            println!("MD {q}: {:?}", procura(q).map(|l| l.iter().map(|x| format!("{} [{} {}] pt={} capa={}", x["title"], x["source"], x["kind"], x["nome_pt"], x["cover"].as_str().map_or(0, |c| c.len()))).collect::<Vec<_>>()));
            println!("BUSCA {q}: {:?}", api::search("ler", q).map(|l| l.iter().take(4).map(|x| format!("{} [{}]", x["title"], x["source"])).collect::<Vec<_>>()));
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        for (n, md, p, l) in [("Magic Emperor pt", "69e218ec-93eb-4025-ae39-33d47b1160e0", 4.0, &["pt-br"][..]), ("Magic Emperor en", "69e218ec-93eb-4025-ae39-33d47b1160e0", 948.0, &["pt-br", "en"]), ("Nano Machine", "6e4805a6-75ab-462d-883c-4ddedb8e4df6", 10.0, &["pt-br", "en"])] {
            let u = onde_ler(md, p, l);
            println!("LER {n} depois do {p}: {u} = {:?}", capitulo_do_link(&u).and_then(numero).map(|x| x.0));
        }
    }
}
