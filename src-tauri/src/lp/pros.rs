//! O que os pros fazem com um campeao. A lista de partidas vem da pagina publica de probuilds do
//! lolvvv (um pedido por campeao, no maximo uma vez por dia); os dados completos, da API da Riot.

use crate::lp::app::App;
use crate::lp::people::riot_for;
use crate::lp::report::{build_report, Report};
use crate::lp::statics::{agent, test_base};
use crate::lp::util::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;

const DAY: i64 = 24 * 3600;
const KEEP: usize = 80;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct ProGame {
    pub name: String,
    pub r: Report,
}
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Set {
    at: i64, // quando a lista foi lida
    tried: i64,
    pub games: Vec<ProGame>,
    bad: Vec<String>, // partidas que nao servem
    #[serde(skip)]
    err: String,
    #[serde(skip)]
    left: usize,
}
#[derive(Default)]
pub struct Pros {
    m: BTreeMap<String, Set>,
    busy: BTreeSet<String>,
}

/// O endereco da pagina de um campeao. So este caminho e lido.
fn page(alias: &str) -> String {
    match test_base() {
        Some(b) => format!("{b}/lolvvv/champion/{alias}/probuilds"),
        None => format!("https://www.lolvvv.com/champion/{alias}/probuilds"),
    }
}

/// parse acha na pagina: codigo da partida, posicao do jogador nela e o nome dele.
fn parse(h: &str) -> Vec<(String, i64, String)> {
    let mut o: Vec<(String, i64, String)> = Vec::new();
    for b in h.split("href=\"/match/").skip(1) {
        let (path, rest, ok) = cut(b, '"');
        let (id, q, _) = cut(path, '?');
        let (plat, num, two) = cut(id, '/');
        let pid = q.split(['&', ';']).find_map(|x| x.strip_prefix("pid=")).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
        if !ok || !two || !(1..=10).contains(&pid) || !["KR", "EUW1", "NA1"].contains(&plat) || num.is_empty() || num.len() > 14 || !num.bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let name = rest.split_once("font-semibold truncate\">").map(|x| cut(x.1, '<').0).unwrap_or("");
        let name: String = name.replace("&amp;", "&").replace("&#x27;", "'").chars().filter(|c| !c.is_control()).take(30).collect();
        let id = format!("{plat}_{num}");
        if !o.iter().any(|x| x.0 == id) {
            o.push((id, pid, name));
        }
    }
    o.truncate(30);
    o
}

fn file(a: &App, champ: &str) -> PathBuf {
    a.dir.join("pros").join(format!("{}.json", safe_name(champ)))
}

/// games devolve o que ja se sabe dos pros com o campeao, sem esperar nada.
pub fn games(a: &App, champ: &str) -> Vec<ProGame> {
    let mut p = lock(&a.pros);
    if !p.m.contains_key(champ) {
        let s = read_json(&file(a, champ)).unwrap_or_default();
        p.m.insert(champ.into(), s);
    }
    p.m[champ].games.clone()
}

/// want pede a atualizacao, se ja passou um dia. Durante uma partida, so quando a pessoa abre a aba.
pub fn want(a: &Arc<App>, champ: &str, asked: bool) {
    let (st, ready) = {
        let s = a.lock();
        (s.st.clone(), s.riot.is_some() && !s.cfg.no_pros)
    };
    let Some(alias) = st.as_ref().and_then(|s| s.champs.get(champ)).map(|c| c.alias.clone()).filter(|_| ready) else { return };
    if !asked && crate::lp::ocupado() {
        return;
    }
    games(a, champ);
    {
        let mut p = lock(&a.pros);
        let now = now_s();
        let s = &p.m[champ];
        // deu errado: espera 10 minutos antes de tentar de novo
        if now - s.at < DAY || now - s.tried < 600 || !p.busy.insert(champ.into()) {
            return;
        }
        if let Some(s) = p.m.get_mut(champ) {
            (s.tried, s.err) = (now, String::new());
        }
    }
    let (a, champ) = (a.clone(), champ.to_string());
    std::thread::spawn(move || {
        crate::lp::os::quiet_thread();
        let e = refresh(&a, &champ, &alias).err();
        let mut p = lock(&a.pros);
        p.busy.remove(&champ);
        if let Some(s) = p.m.get_mut(&champ) {
            s.left = 0;
            match e {
                Some(e) => s.err = e,
                None => s.at = now_s(),
            }
            s.games.sort_by_key(|g| -g.r.when);
            // a escolha de um patch antigo ja nao vale
            let mut v: Vec<String> = s.games.iter().map(|g| g.r.patch.clone()).collect();
            v.dedup();
            v.truncate(2);
            s.games.retain(|g| v.contains(&g.r.patch));
            s.games.truncate(KEEP);
            let n = s.bad.len().saturating_sub(100);
            s.bad.drain(..n);
            let _ = write_atomic(&file(&a, &champ), &serde_json::to_vec(s).unwrap_or_default());
        }
    });
}

fn refresh(a: &App, champ: &str, alias: &str) -> Result<(), String> {
    let st = a.lock().st.clone().ok_or("carregando")?;
    let off = "Não consegui abrir a lista do lolvvv agora.";
    let mut res = agent(25).get(page(alias)).header("User-Agent", concat!("Tsuzuku/", env!("CARGO_PKG_VERSION"), " (+https://github.com/KrulTepesk/tsuzuku)")).call().map_err(|_| off)?;
    if res.status().as_u16() != 200 {
        return Err(format!("O lolvvv respondeu com erro {}.", res.status().as_u16()));
    }
    let mut h = String::new();
    res.body_mut().as_reader().take(6 << 20).read_to_string(&mut h).map_err(|_| off)?;
    let l = parse(&h);
    if l.is_empty() && !h.contains("robuilds") {
        return Err("A página do lolvvv mudou e o app não achou a lista de partidas.".into());
    }
    let todo: Vec<_> = {
        let p = lock(&a.pros);
        let s = &p.m[champ];
        l.into_iter().filter(|x| !s.games.iter().any(|g| g.r.id == x.0) && !s.bad.contains(&x.0)).collect()
    };
    let mut fail = None;
    for (i, (id, pid, name)) in todo.iter().enumerate() {
        if let Some(s) = lock(&a.pros).m.get_mut(champ) {
            s.left = todo.len() - i;
        }
        let Some((r, ctx)) = riot_for(a, id) else { return Err("Conecte com a Riot para ver os pros.".into()) };
        let m = match r.game(&ctx, false, id) {
            Ok(m) => m,
            Err(e) if e.not_found() => {
                if let Some(s) = lock(&a.pros).m.get_mut(champ) {
                    s.bad.push(id.clone());
                }
                continue;
            }
            Err(e) if e.key() => return Err(format!("A Riot não entregou as partidas: {e}.")),
            Err(e) => {
                fail = Some(format!("Faltaram algumas partidas: {e}."));
                continue;
            }
        };
        let tl = r.timeline(&ctx, false, id).ok();
        let who = m.info.p.iter().find(|p| p.id == *pid && p.champ.to_lowercase() == champ).map(|p| p.puuid.clone());
        let rp = who.and_then(|w| build_report(&m, tl.as_ref(), &w, &st)).map(|mut r| {
            // aqui so interessa o que ele escolheu
            (r.deaths, r.gold_diff, r.flags) = (vec![], vec![], vec![]);
            r
        });
        if let Some(s) = lock(&a.pros).m.get_mut(champ) {
            match rp {
                Some(r) => s.games.push(ProGame { name: name.clone(), r }),
                None => s.bad.push(id.clone()),
            }
        }
    }
    fail.map_or(Ok(()), Err)
}

/// view e o andamento, para a tela.
pub fn view(a: &App, champ: &str) -> Value {
    games(a, champ);
    let off = a.lock().cfg.no_pros;
    let p = lock(&a.pros);
    let s = &p.m[champ];
    json!({"loading": p.busy.contains(champ), "left": s.left, "error": s.err, "at": s.at * 1000, "off": off, "n": s.games.len()})
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Um pedido a pagina de verdade, para saber se ela ainda e lida.
    #[test]
    #[ignore]
    fn lista_de_verdade() {
        let mut r = agent(25).get(page("Seraphine")).header("User-Agent", "Tsuzuku (+https://github.com/KrulTepesk/tsuzuku)").call().unwrap();
        let mut h = String::new();
        r.body_mut().as_reader().take(6 << 20).read_to_string(&mut h).unwrap();
        let v = parse(&h);
        println!("{v:?}");
        assert!(v.len() >= 5 && v.iter().all(|x| !x.2.is_empty()));
    }
    #[test]
    fn le_a_lista() {
        let h = r#"<a class="x" href="/match/KR/8524317367?cat=participants&amp;pid=10"><img alt="Meiko"/><div class="font-semibold truncate">Meiko</div></a>
            <a href="/match/EUW1/8077543150?cat=participants&amp;pid=5"><div class="font-semibold truncate">O&#x27;Neil</div></a>
            <a href="/match/KR/8524317367?cat=participants&amp;pid=10"></a><a href="/match/KR/../../x?pid=1"></a><a href="/match/XX/1?pid=1"></a><a href="/match/KR/12?pid=99"></a>"#;
        let v = parse(h);
        assert_eq!(v, vec![("KR_8524317367".into(), 10, "Meiko".into()), ("EUW1_8077543150".into(), 5, "O'Neil".into())]);
        assert!(parse("<html>nada</html>").is_empty());
    }
}
