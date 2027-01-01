//! Pagina da obra: a ordem para assistir, os filmes da mesma saga e os parecidos. E o nome brasileiro de series e filmes.
use crate::{api, db, extras};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

const SEMANA: i64 = 7 * 86400;

fn sparql(q: &str) -> Result<Vec<Value>, String> {
    let u = api::base("TG_WIKIDATA", "https://query.wikidata.org");
    let r = api::done("Wikidata", api::agent().get(&format!("{u}/sparql")).query("format", "json").query("query", q).call())?;
    Ok(r["results"]["bindings"].as_array().cloned().unwrap_or_default().iter()
        .map(|b| Value::Object(b.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v["value"].clone())).collect()).unwrap_or_default())).collect())
}

/// So letras e numeros: o codigo vai dentro da pergunta.
fn codigo(s: &str) -> Option<&str> {
    Some(s).filter(|s| !s.is_empty() && s.len() < 20 && s.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn guardado(m: &Mutex<Connection>, k: &str, f: impl FnOnce() -> Result<Value, String>) -> Result<Value, String> {
    let ja: Option<(String, i64)> = m.lock().unwrap().query_row("SELECT dados, ts FROM obras WHERE key=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).ok();
    let le = |x: &(String, i64)| serde_json::from_str::<Value>(&x.0).ok();
    if let Some(v) = ja.as_ref().filter(|x| x.1 > db::now() - SEMANA).and_then(le) {
        return Ok(v);
    }
    match f() {
        // pela metade: mostra, mas da proxima vez procura de novo
        Ok(v) if v["parcial"] == true => Ok(v),
        Ok(v) => {
            let _ = m.lock().unwrap().execute("INSERT OR REPLACE INTO obras(key,dados,ts) VALUES(?1,?2,?3)", params![k, v.to_string(), db::now()]);
            Ok(v)
        }
        // sem internet, o que ja tinha serve
        Err(e) => ja.as_ref().and_then(le).ok_or(e),
    }
}

/// A imagem larga da obra, guardada por uma semana.
pub fn arte(m: &Mutex<Connection>, id: i64) -> Result<Value, String> {
    let (s, i): (String, String) = m.lock().unwrap().query_row("SELECT COALESCE(source,''), COALESCE(source_id,'') FROM items WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    guardado(m, &format!("arte|{s}|{i}"), || Ok(api::arte(&s, &i)?.as_str().filter(|u| u.starts_with("https://")).map(|u| json!(u)).unwrap_or_default()))
}

/* ---------- a ordem, em animes e mangas ---------- */

/// (obra, relacao, a outra). "A SEQUEL B": B continua A.
type Liga = (i64, String, i64);

/// As obras ligadas por continuacao, a partir de uma.
fn linha(ini: i64, l: &[Liga]) -> BTreeSet<i64> {
    let (mut v, mut f) = (BTreeSet::from([ini]), VecDeque::from([ini]));
    while let Some(x) = f.pop_front() {
        for (a, r, b) in l.iter().filter(|x| x.1 == "SEQUEL" || x.1 == "PREQUEL") {
            let _ = r;
            for (de, para) in [(a, b), (b, a)] {
                if *de == x && v.insert(*para) {
                    f.push_back(*para);
                }
            }
        }
    }
    v
}

/// A historia principal. Quem abriu um especial ve a serie de onde ele veio.
fn principal(ini: i64, l: &[Liga], tem: &dyn Fn(i64) -> bool) -> BTreeSet<i64> {
    let (mut v, mut foi) = (linha(ini, l), BTreeSet::new());
    // so sobe para quem tem mais historias penduradas: o AniList da "pai" ate para One Piece
    let filhos = |v: &BTreeSet<i64>| l.iter().filter_map(|(a, r, b)| match r.as_str() {
        "SIDE_STORY" if v.contains(a) => Some(*b),
        "PARENT" if v.contains(b) => Some(*a),
        _ => None,
    }).filter(|x| !v.contains(x)).collect::<BTreeSet<_>>().len();
    while let Some(p) = l.iter().find(|(a, r, b)| r == "PARENT" && v.contains(a) && !v.contains(b) && tem(*b) && !foi.contains(b) && filhos(&linha(*b, l)) > filhos(&v)).map(|x| x.2) {
        foi.extend(v.iter().copied());
        v = linha(p, l);
    }
    v
}

fn anilist(id: i64, manga: bool) -> Result<Value, String> {
    // dois passos por pergunta: uma saga longa chega inteira em poucas
    const NO: &str = "id type format isAdult status";
    let q = format!("query($i:[Int]){{Page(perPage:50){{media(id_in:$i){{isAdult startDate{{year month day}} relations{{edges{{relationType(version:2) node{{{NO} relations{{edges{{relationType(version:2) node{{{NO}}}}}}}}}}}}} {}}}}}}}", api::MEDIA);
    let tipo = if manga { "MANGA" } else { "ANIME" };
    let mut nos: BTreeMap<i64, Value> = BTreeMap::new();
    let mut l: Vec<Liga> = vec![];
    let mut fila = vec![id];
    // quem entrou por derivado ou outra versao aparece, mas nao puxa mais ninguem
    let mut folha: BTreeSet<i64> = BTreeSet::new();
    let mut parcial = false;
    for volta in 0..9 {
        fila.retain(|x| !nos.contains_key(x));
        fila.sort();
        fila.dedup();
        fila.truncate(50);
        if fila.is_empty() || nos.len() >= 80 {
            break;
        }
        if volta > 0 {
            std::thread::sleep(Duration::from_millis(if cfg!(debug_assertions) { 5 } else { 700 }));
        }
        let d = match api::anilist(&q, json!({"i": fila})) {
            Ok(d) => d,
            Err(e) if nos.is_empty() => return Err(e),
            Err(_) => { parcial = true; break } // fica com o que ja veio
        };
        fila.clear();
        let mut lig = |a: i64, r: &Value, nos: &BTreeMap<i64, Value>, fila: &mut Vec<i64>| {
            let mut segue = vec![];
            for e in r["edges"].as_array().unwrap_or(&vec![]) {
                let (n, r) = (&e["node"], e["relationType"].as_str().unwrap_or(""));
                let Some(b) = n["id"].as_i64() else { continue };
                let serve = n["type"] == tipo && n["isAdult"] != true && n["status"] != "CANCELLED" && !["MUSIC", "NOVEL"].iter().any(|f| n["format"] == *f);
                if !serve || !["SEQUEL", "PREQUEL", "PARENT", "SIDE_STORY", "SPIN_OFF", "SUMMARY", "ALTERNATIVE"].contains(&r) || folha.contains(&a) {
                    continue;
                }
                if (r == "SPIN_OFF" || r == "ALTERNATIVE") && !nos.contains_key(&b) && !l.iter().any(|x| x.2 == b) {
                    folha.insert(b);
                } else if r != "SPIN_OFF" && r != "ALTERNATIVE" {
                    folha.remove(&b);
                }
                l.push((a, r.into(), b));
                fila.push(b);
                segue.push((b, n["relations"].clone()));
            }
            segue
        };
        for m in d["Page"]["media"].as_array().unwrap_or(&vec![]) {
            let Some(a) = m["id"].as_i64() else { continue };
            nos.insert(a, m.clone());
            for (b, r) in lig(a, &m["relations"], &nos, &mut fila) {
                lig(b, &r, &nos, &mut fila);
            }
        }
    }
    let p = principal(id, &l, &|x| nos.contains_key(&x));
    let (mut ordem, mut extras) = (vec![], vec![]);
    for (i, m) in &nos {
        let mut x = api::from_media(m);
        let d = &m["startDate"];
        let n = |k: &str| d[k].as_i64();
        x["ano"] = d["year"].clone();
        x["formato"] = m["format"].clone();
        x["saiu"] = json!(m["status"] != "NOT_YET_RELEASED");
        x["quando"] = json!(n("year").map_or(99_999_999, |a| a * 10_000 + n("month").unwrap_or(13) * 100 + n("day").unwrap_or(32)));
        if p.contains(i) {
            ordem.push(x);
        } else {
            let de = |rs: &[&str]| l.iter().any(|(_, r, b)| b == i && rs.contains(&r.as_str()));
            x["rel"] = json!(if de(&["SUMMARY"]) { "resumo" } else if de(&["SIDE_STORY"]) { "paralela" } else if de(&["SPIN_OFF"]) { "derivado" } else if de(&["ALTERNATIVE"]) { "versao" } else { "paralela" });
            extras.push(x);
        }
    }
    for v in [&mut ordem, &mut extras] {
        v.sort_by_key(|x| (x["quando"].as_i64(), x["source_id"].as_str().and_then(|s| s.parse::<i64>().ok())));
    }
    Ok(json!({"ordem": ordem, "extras": extras, "parcial": parcial}))
}

/* ---------- filmes da mesma saga ---------- */

fn filme(i: &str, nome: &str, ano: Option<&str>) -> Value {
    json!({"kind": "filme", "title": nome, "alt": ano, "ano": ano.and_then(|a| a.parse::<i64>().ok()), "source": "imdb", "source_id": i,
        "cover": format!("https://images.metahub.space/poster/medium/{i}/img"), "info": format!("https://www.imdb.com/title/{i}/")})
}

/// Um filme pode estar em varias colecoes ("Vingadores", "Fase Tres", "Universo Marvel"): vale a menor.
fn escolhe_saga(rows: &[Value], pt: bool) -> Value {
    let mut g: BTreeMap<&str, BTreeMap<&str, &Value>> = BTreeMap::new();
    for r in rows {
        if let (Some(s), Some(i)) = (r["s"].as_str(), r["i"].as_str()) {
            g.entry(s).or_default().entry(i).or_insert(r);
        }
    }
    let Some(m) = g.into_values().filter(|m| m.len() > 1).min_by_key(|m| m.len()) else { return json!({"ordem": []}) };
    let hoje = db::now();
    let mut v: Vec<(String, Value)> = m.iter().map(|(i, r)| {
        let d = r["dt"].as_str().unwrap_or("");
        let ano = d.get(..4).filter(|a| a.chars().all(|c| c.is_ascii_digit()));
        let orig = [&r["en"], &r["mul"], &r["pt"]].into_iter().find_map(|x| x.as_str()).unwrap_or("?");
        let mut x = filme(i, if pt { r["pt"].as_str().unwrap_or(orig) } else { orig }, ano);
        x["original"] = json!(orig);
        x["saiu"] = json!(api::iso(d).is_some_and(|t| t <= hoje));
        (if d.is_empty() { "9999".into() } else { d.to_string() }, x)
    }).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    let nome = m.values().find_map(|r| r["sp"].as_str().or(r["se"].as_str()));
    json!({"saga": nome, "ordem": v.into_iter().map(|x| x.1).collect::<Vec<_>>()})
}

fn saga(id: &str, pt: bool) -> Result<Value, String> {
    let i = codigo(id).ok_or("Código do filme inválido.")?;
    let l = sparql(&format!("SELECT ?s ?i (MIN(?d) AS ?dt) (SAMPLE(?p) AS ?pt) (SAMPLE(?e) AS ?en) (SAMPLE(?u) AS ?mul) (SAMPLE(?a) AS ?sp) (SAMPLE(?b) AS ?se) WHERE{{\
        ?x wdt:P345 \"{i}\"; wdt:P179 ?s. MINUS{{?s wdt:P31 wd:Q13406463}} ?m wdt:P179 ?s; wdt:P345 ?i; wdt:P31/wdt:P279* wd:Q11424. FILTER(STRSTARTS(?i,\"tt\")) MINUS{{?m wdt:P31 wd:Q24862}}\
        OPTIONAL{{?m wdt:P577 ?d}} OPTIONAL{{?m rdfs:label ?p FILTER(LANG(?p)=\"pt-br\")}} OPTIONAL{{?m rdfs:label ?e FILTER(LANG(?e)=\"en\")}} OPTIONAL{{?m rdfs:label ?u FILTER(LANG(?u)=\"mul\")}}\
        OPTIONAL{{?s rdfs:label ?a FILTER(LANG(?a)=\"pt-br\")}} OPTIONAL{{?s rdfs:label ?b FILTER(LANG(?b)=\"en\")}}}} GROUP BY ?s ?i LIMIT 400"))?;
    Ok(escolhe_saga(&l, pt))
}

fn obra(m: &Mutex<Connection>, id: i64) -> Result<(Value, bool), String> {
    let c = m.lock().unwrap();
    let v = db::rows(&c, "SELECT id, kind, title, source, source_id, genres FROM items WHERE id=?1", &[&id]).map_err(|e| e.to_string())?;
    Ok((v.into_iter().next().ok_or("Essa obra não está mais na estante.")?, db::setting(&c, "nomes").as_deref() == Some("pt")))
}

pub fn ordem(m: &Mutex<Connection>, id: i64) -> Result<Value, String> {
    let (i, pt) = obra(m, id)?;
    let sid = i["source_id"].as_str().unwrap_or("").to_string();
    match i["source"].as_str() {
        Some("anilist") => guardado(m, &format!("ordem|{sid}"), || anilist(sid.parse().map_err(|_| "Código da obra inválido.")?, ["manga", "manhua", "manhwa", "novel"].iter().any(|k| i["kind"] == *k))),
        Some("imdb") => guardado(m, &format!("ordem|{sid}|{pt}"), || saga(&sid, pt)),
        Some("tvmaze") => guardado(m, &format!("ordem|tv{sid}"), || {
            let agora = db::now();
            Ok(json!({"temporadas": api::tvmaze_seasons(&sid)?.into_iter().map(|(n, de, ate)| json!({"n": n, "de": de, "ate": ate, "saiu": de.is_some_and(|d| d <= agora)})).collect::<Vec<_>>()}))
        }),
        _ => Ok(json!({})),
    }
}

/* ---------- parecidos ---------- */

/// Do mesmo genero e com nota boa, entre os mais vistos agora.
fn do_genero(serie: bool, id: &str, gs: &[String]) -> Result<Vec<Value>, String> {
    let gs: Vec<String> = gs.iter().map(|g| if g == "Science-Fiction" { "Sci-Fi".into() } else { g.clone() }).collect();
    // Drama combina com quase tudo: so entra na procura se nao houver outro
    let mut busca: Vec<&String> = gs.iter().filter(|g| *g != "Drama").collect();
    if busca.is_empty() {
        busca = gs.iter().collect();
    }
    let mut v: HashMap<String, (f64, Value)> = HashMap::new();
    let mut erro = None;
    for g in busca.iter().take(3) {
        let l = match extras::catalogo(serie, &format!("genre={g}")) {
            Ok(l) => l,
            Err(e) => { erro = Some(e); continue }
        };
        for x in l {
            let t = |k: &str| x[k].as_str().unwrap_or("").to_string();
            let nota: f64 = t("imdbRating").parse().unwrap_or(0.0);
            let dele: Vec<&str> = x["genre"].as_array().or(x["genres"].as_array()).map(|l| l.iter().filter_map(|g| g.as_str()).collect()).unwrap_or_default();
            let comum = gs.iter().filter(|g| dele.contains(&g.as_str())).count();
            if t("id") == id || t("id").is_empty() || nota < 6.8 || comum < gs.len().min(2) {
                continue;
            }
            let ano: String = t("releaseInfo").chars().take(4).collect();
            let mut y = filme(&t("id"), &t("name"), Some(&ano));
            y["nota"] = json!(nota);
            y["genres"] = json!(dele);
            if serie {
                (y["kind"], y["source"]) = (json!("serie"), json!("imdb-serie"));
            }
            v.insert(t("id"), (comum as f64 + nota / 5.0, y));
        }
    }
    if let (true, Some(e)) = (v.is_empty(), erro) {
        return Err(e);
    }
    let mut v: Vec<_> = v.into_values().collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1["source_id"].as_str().cmp(&b.1["source_id"].as_str())));
    Ok(v.into_iter().take(18).map(|x| x.1).collect())
}

pub fn parecidos(m: &Mutex<Connection>, id: i64) -> Result<Value, String> {
    let (i, _) = obra(m, id)?;
    let sid = i["source_id"].as_str().unwrap_or("").to_string();
    let gs: Vec<String> = i["genres"].as_str().and_then(|g| serde_json::from_str(g).ok()).unwrap_or_default();
    match i["source"].as_str() {
        Some("anilist") => guardado(m, &format!("igual|{sid}"), || {
            let n: i64 = sid.parse().map_err(|_| "Código da obra inválido.")?;
            let q = format!("query($i:[Int]){{Page(perPage:1){{media(id_in:$i){{id recommendations(sort:RATING_DESC,perPage:24){{nodes{{rating mediaRecommendation{{isAdult {}}}}}}}}}}}}}", api::MEDIA);
            let d = api::anilist(&q, json!({"i": [n]}))?;
            Ok(json!(d["Page"]["media"][0]["recommendations"]["nodes"].as_array().unwrap_or(&vec![]).iter()
                .filter(|x| x["mediaRecommendation"].is_object() && x["mediaRecommendation"]["isAdult"] != true && x["rating"].as_i64().unwrap_or(0) > 0)
                .take(18).map(|x| api::from_media(&x["mediaRecommendation"])).collect::<Vec<_>>()))
        }),
        Some(s @ ("imdb" | "tvmaze")) if !gs.is_empty() => guardado(m, &format!("igual|{s}{sid}"), || Ok(json!(do_genero(s == "tvmaze", &sid, &gs)?))),
        _ => Ok(json!([])),
    }
}

/* ---------- nome brasileiro ---------- */

/// Procura o nome brasileiro do que ainda nao foi olhado. Ele tambem ajuda a reconhecer o titulo na Netflix e nos arquivos.
pub fn nomes(m: &Mutex<Connection>) -> usize {
    let l = db::rows(&m.lock().unwrap(), "SELECT id, title, orig, source, source_id FROM items WHERE nome_pt IS NULL AND source IN ('tvmaze','imdb') ORDER BY updated DESC LIMIT 80", &[]).unwrap_or_default();
    let mut n = 0;
    let mut poe = |i: &Value, nome: Option<&str>| {
        let t = i["orig"].as_str().or(i["title"].as_str()).unwrap_or("");
        let nome = nome.map(str::trim).filter(|x| api::norm(x) != api::norm(t) && x.chars().count() < 160).unwrap_or("");
        n += m.lock().unwrap().execute("UPDATE items SET nome_pt=?2 WHERE id=?1", params![i["id"].as_i64(), nome]).unwrap_or(0);
    };
    for i in l.iter().filter(|i| i["source"] == "tvmaze") {
        std::thread::sleep(Duration::from_millis(if cfg!(debug_assertions) { 5 } else { 600 }));
        match api::tvmaze_br(i["source_id"].as_str().unwrap_or("")) {
            Ok(x) => poe(i, x.as_deref()),
            Err(_) => break, // tenta na proxima
        }
    }
    let f: Vec<&Value> = l.iter().filter(|i| i["source"] == "imdb").collect();
    for g in f.chunks(40) {
        let ids: Vec<String> = g.iter().filter_map(|i| codigo(i["source_id"].as_str()?)).map(|i| format!("\"{i}\"")).collect();
        let Ok(r) = sparql(&format!("SELECT ?i ?l WHERE{{VALUES ?i{{{}}} ?x wdt:P345 ?i; rdfs:label ?l FILTER(LANG(?l)=\"pt-br\")}}", ids.join(" "))) else { break };
        for i in g {
            poe(i, r.iter().find(|x| x["i"] == i["source_id"]).and_then(|x| x["l"].as_str()));
        }
    }
    aplica(&m.lock().unwrap());
    n
}

/// Novels que entraram como manga, antes de o app ter esse tipo. Cada obra e conferida uma vez.
pub fn novels(m: &Mutex<Connection>) -> usize {
    let (ja, l) = {
        let c = m.lock().unwrap();
        let ja: std::collections::HashSet<i64> = db::setting(&c, "novel_vistos").and_then(|x| serde_json::from_str(&x).ok()).unwrap_or_default();
        let l: Vec<i64> = db::rows(&c, "SELECT source_id FROM items WHERE source='anilist' AND kind IN ('manga','manhua','manhwa')", &[]).unwrap_or_default().iter().filter_map(|x| x["source_id"].as_str()?.parse().ok()).filter(|i| !ja.contains(i)).collect();
        (ja, l)
    };
    let (mut ja, mut n) = (ja, 0);
    for g in l.chunks(50) {
        let Ok(v) = api::sao_novels(g) else { break };
        let c = m.lock().unwrap();
        for i in &v {
            n += c.execute("UPDATE items SET kind='novel', latest=NULL, md_id=NULL WHERE source='anilist' AND source_id=?1", [i.to_string()]).unwrap_or(0);
        }
        ja.extend(g);
        let _ = db::set_setting(&c, "novel_vistos", &serde_json::json!(ja).to_string());
        drop(c);
        std::thread::sleep(Duration::from_millis(if cfg!(debug_assertions) { 5 } else { 1500 }));
    }
    n
}

/// Troca o titulo mostrado conforme a escolha em Ajustes. O outro nome fica guardado, e o que a pessoa escreveu nao muda.
pub fn aplica(c: &Connection) {
    if db::setting(c, "nomes").as_deref() == Some("pt") {
        let _ = c.execute("UPDATE items SET orig=title, title=nome_pt WHERE COALESCE(nome_pt,'')<>'' AND orig IS NULL AND title<>nome_pt AND source IN ('tvmaze','imdb')", []);
    } else {
        let _ = c.execute("UPDATE items SET nome_pt=CASE WHEN title=nome_pt THEN nome_pt ELSE '' END, title=CASE WHEN title=nome_pt THEN orig ELSE title END, orig=NULL WHERE orig IS NOT NULL", []);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historia_principal() {
        let r = |a: i64, r: &str, b: i64| (a, r.to_string(), b);
        // 1 > 2 > 3 (filme) > 4. 10 e um especial de 2, com continuacao 11. 20 e outra versao.
        let l = vec![r(1, "SEQUEL", 2), r(2, "PREQUEL", 1), r(2, "SEQUEL", 3), r(3, "SEQUEL", 4), r(2, "SIDE_STORY", 10), r(10, "PARENT", 2), r(10, "SEQUEL", 11), r(1, "ALTERNATIVE", 20)];
        let q = BTreeSet::from([1, 2, 3, 4]);
        assert_eq!(principal(1, &l, &|_| true), q);
        assert_eq!(principal(4, &l, &|_| true), q);
        assert_eq!(principal(11, &l, &|_| true), q, "o especial leva a serie");
        assert_eq!(principal(20, &l, &|_| true), BTreeSet::from([20]));
        // One Piece: tem um pai estranho no AniList, mas e a principal
        assert_eq!(principal(1, &[r(1, "PARENT", 5), r(1, "SIDE_STORY", 7), r(7, "PARENT", 1), r(1, "SIDE_STORY", 8)], &|_| true), BTreeSet::from([1]));
        // pai e filho apontando um para o outro nao trava
        assert_eq!(principal(1, &[r(1, "PARENT", 2), r(2, "PARENT", 1)], &|_| true), BTreeSet::from([1]));
        // filme de Naruto: aponta para outros filmes como paralelos, mas a serie tem mais
        let n = [r(3, "PARENT", 1), r(3, "SIDE_STORY", 4), r(1, "SIDE_STORY", 3), r(1, "SIDE_STORY", 4), r(1, "SIDE_STORY", 5), r(1, "SEQUEL", 2)];
        assert_eq!(principal(3, &n, &|_| true), BTreeSet::from([1, 2]));
    }

    #[test]
    fn menor_saga() {
        let r = |s: &str, i: &str, d: &str| json!({"s": s, "i": i, "dt": d, "en": format!("Movie {i}"), "pt": if i == "tt1" { json!("Filme Um") } else { Value::Null }, "se": s});
        let l = vec![r("MCU", "tt1", "2012-04-11T00:00:00Z"), r("MCU", "tt2", "2015-04-13T00:00:00Z"), r("MCU", "tt9", "2008-04-14T00:00:00Z"), r("Avengers", "tt2", "2015-04-13T00:00:00Z"), r("Avengers", "tt1", "2012-04-11T00:00:00Z"), r("Só ele", "tt1", "2012-04-11T00:00:00Z")];
        let v = escolhe_saga(&l, true);
        assert_eq!(v["saga"], "Avengers");
        let n: Vec<_> = v["ordem"].as_array().unwrap().iter().map(|x| x["title"].as_str().unwrap()).collect();
        assert_eq!(n, ["Filme Um", "Movie tt2"]);
        assert_eq!(escolhe_saga(&l, false)["ordem"][0]["title"], "Movie tt1");
        assert_eq!(escolhe_saga(&l[5..], true)["ordem"], json!([]));
        assert!(codigo("tt1\"} DROP").is_none() && codigo("tt0111161").is_some());
    }

    #[test]
    fn troca_e_volta() {
        let c = Connection::open_in_memory().unwrap();
        db::init(&c).unwrap();
        let mut ids = vec![];
        for (t, n) in [("Severance", "Ruptura"), ("The Bear", "O Urso"), ("Vikings", "")] {
            let id = db::save_item(&c, &json!({"kind": "serie", "title": t, "source": "tvmaze", "source_id": t})).unwrap();
            c.execute("UPDATE items SET nome_pt=?2 WHERE id=?1", params![id, n]).unwrap();
            ids.push(id);
        }
        let ver = || -> Vec<String> { db::rows(&c, "SELECT title FROM items ORDER BY id", &[]).unwrap().iter().map(|x| x["title"].as_str().unwrap().into()).collect() };
        aplica(&c);
        assert_eq!(ver(), ["Severance", "The Bear", "Vikings"]);
        db::set_setting(&c, "nomes", "pt").unwrap();
        aplica(&c);
        aplica(&c);
        assert_eq!(ver(), ["Ruptura", "O Urso", "Vikings"]);
        // a pessoa mudou um na mao: ninguem mexe nele
        db::save_item(&c, &json!({"id": ids[1], "title": "Urso (a série)"})).unwrap();
        aplica(&c);
        db::set_setting(&c, "nomes", "").unwrap();
        aplica(&c);
        assert_eq!(ver(), ["Severance", "Urso (a série)", "Vikings"]);
        db::set_setting(&c, "nomes", "pt").unwrap();
        aplica(&c);
        assert_eq!(ver(), ["Ruptura", "Urso (a série)", "Vikings"]);
    }

    /// Contra os sites de verdade: cargo test rede_obras -- --ignored --nocapture
    #[test]
    #[ignore]
    fn rede_obras() {
        let t = |v: &Value| v.as_array().map(|l| l.iter().map(|x| format!("{} ({}{})", x["title"].as_str().unwrap_or("?"), x["ano"], x["rel"].as_str().map(|r| format!(", {r}")).unwrap_or_default())).collect::<Vec<_>>().join(" | ")).unwrap_or_default();
        for (k, q) in [("serie", "ruptura"), ("serie", "a casa do dragão"), ("serie", "arquivo x"), ("serie", "harry potter"), ("serie", "the off"), ("anime", "ataque dos titãs"), ("anime", "diários de uma apotecária"), ("anime", "caçadores de demônios"), ("ler", "ataque dos titãs"), ("filme", "um sonho de liberdade")] {
            println!("BUSCA {k} {q}: {:?}", api::search(k, q).map(|l| l.iter().take(4).map(|x| x["title"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>()));
            std::thread::sleep(Duration::from_secs(1));
        }
        for (n, i, m) in [("One Piece mangá", 30013, true), ("Naruto the Movie", 442, false), ("Frieren mini", 170068, false), ("Attack on Titan OVA", 18397, false), ("One Piece Film Red", 141902, false)] {
            match anilist(i, m) {
                Ok(v) => println!("ORDEM {n}: {}\n   extras {}: {}", format!("[parcial {}] {}", v["parcial"], t(&v["ordem"])), v["extras"].as_array().unwrap().len(), t(&v["extras"]).chars().take(700).collect::<String>()),
                Err(e) => println!("ORDEM {n}: ERRO {e}"),
            }
            std::thread::sleep(Duration::from_secs(3));
        }
        for i in ["tt0120737", "tt4154796", "tt0241527", "tt0114709", "tt0111161", "tt2911666", "tt0076759", "tt0088763"] {
            println!("SAGA {i}: {:?}", saga(i, true).map(|v| format!("{} = {}", v["saga"], t(&v["ordem"]))));
            std::thread::sleep(Duration::from_secs(1));
        }
        for (s, g) in [(true, vec!["Drama", "Science-Fiction", "Mystery"]), (false, vec!["Horror", "Thriller"]), (false, vec!["Drama"])] {
            println!("GENERO {g:?}: {:?}", do_genero(s, "x", &g.iter().map(|x| x.to_string()).collect::<Vec<_>>()).map(|v| v.iter().map(|x| format!("{} {} {}", x["title"], x["ano"], x["nota"])).collect::<Vec<_>>()));
        }
        let c = Connection::open_in_memory().unwrap();
        db::init(&c).unwrap();
        for (k, s, i, n) in [("serie", "tvmaze", "44933", "Severance"), ("serie", "tvmaze", "82", "Game of Thrones"), ("filme", "imdb", "tt1375666", "Inception"), ("filme", "imdb", "tt0111161", "The Shawshank Redemption"), ("filme", "imdb", "tt4154796", "Avengers: Endgame")] {
            db::save_item(&c, &json!({"kind": k, "title": n, "source": s, "source_id": i})).unwrap();
        }
        let m = Mutex::new(c);
        println!("NOMES {} {:?}", nomes(&m), db::rows(&m.lock().unwrap(), "SELECT title, nome_pt FROM items", &[]).unwrap());
    }
}
