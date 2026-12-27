//! O historico de um jogador e o placar de uma partida, quando a pessoa clica nele.
//! So dados publicos da API oficial. Quem o jogo esconde nao tem codigo, entao nao abre;
//! partida personalizada nunca aparece.

use crate::lp::agg::{pos_letter, spell_key};
use crate::lp::app::App;
use crate::lp::riot::{region, Match, Participant, Res, Riot};
use crate::lp::util::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

const KEEP: usize = 400;

/// As partidas ja baixadas, para nao gastar o limite da chave duas vezes.
#[derive(Default)]
pub struct Games {
    m: BTreeMap<String, Arc<Match>>,
    order: VecDeque<String>,
}
impl Games {
    fn put(&mut self, id: &str, m: Arc<Match>) {
        if self.m.insert(id.into(), m).is_none() {
            self.order.push_back(id.into());
            if self.order.len() > KEEP {
                if let Some(k) = self.order.pop_front() {
                    self.m.remove(&k);
                }
            }
        }
    }
}

/// riot_for devolve a conexao da regiao de uma partida. Cada regiao tem o seu proprio limite;
/// a da pessoa usa a conexao que ja existe, para as duas nao somarem consultas.
pub fn riot_for(a: &App, id: &str) -> Option<(Arc<Riot>, Arc<Ctx>)> {
    let plat = cut(id, '_').0.to_lowercase();
    let reg = region(&plat)?;
    let (home, key, ctx) = {
        let s = a.lock();
        (s.riot.clone()?, s.key.clone(), s.ctx.clone()?)
    };
    if region(&home.platform) == Some(reg) {
        return Some((home, ctx));
    }
    let mut m = lock(&a.others);
    let r = m.entry(format!("{reg}|{key}")).or_insert_with(|| Arc::new(Riot::new(&key, &plat))).clone();
    Some((r, ctx))
}

pub fn game(a: &App, id: &str) -> Result<Arc<Match>, String> {
    if let Some(m) = lock(&a.games).m.get(id) {
        return Ok(m.clone());
    }
    let (r, ctx) = riot_for(a, id).ok_or("Conecte com a Riot para ver partidas.")?;
    let m = Arc::new(r.game(&ctx, false, id).map_err(|e| format!("Não consegui abrir a partida: {e}."))?);
    lock(&a.games).put(id, m.clone());
    Ok(m)
}
pub fn keep(g: &Mutex<Games>, id: &str, m: Arc<Match>) {
    lock(g).put(id, m)
}

fn name(p: &Participant) -> String {
    if p.rname.is_empty() { String::new() } else { format!("{}#{}", p.rname, p.rtag) }
}
/// Personalizadas (fila 0) e tutoriais ficam de fora.
fn shows(m: &Match) -> bool {
    m.info.queue != 0 && !(2000..3000).contains(&m.info.queue)
}

/// player e o topo do painel: elo, maestria e a lista de partidas a carregar.
pub fn player(a: &App, id: &str, champ: &str, ranked: bool, start: usize) -> Result<Value, String> {
    let (r, ctx, st) = {
        let s = a.lock();
        (s.riot.clone(), s.ctx.clone(), s.st.clone())
    };
    let (Some(r), Some(ctx), Some(st)) = (r, ctx, st) else { return Err("Conecte com a Riot para ver o histórico.".into()) };
    if id.is_empty() || id.len() > 100 {
        return Err("Esse jogador está com o nome oculto.".into());
    }
    a.hold.store(a.hold.load(Ordering::Relaxed).max(now_s() + 45), Ordering::Relaxed); // a coleta cede o limite
    let q = format!("{}start={start}&count=20", if ranked { "type=ranked&" } else { "" });
    let ids = r.ids(&ctx, false, id, &q).map_err(|e| format!("Não consegui abrir o histórico: {e}."))?;
    let mut o = json!({"id": id, "ids": ids, "more": ids.len() == 20});
    if start == 0 {
        let lg: Res<_> = r.leagues(&ctx, id);
        let lg: Vec<Value> = lg.unwrap_or_default().iter().map(|l| json!({"queue": l.queue, "tier": l.tier, "rank": l.rank, "lp": l.lp, "w": l.wins, "l": l.losses})).collect();
        o["leagues"] = json!(lg);
        if let Some(c) = st.champs.get(champ) {
            o["mastery"] = json!(r.mastery(&ctx, id, c.id).map(|m| m.points).unwrap_or(0));
        }
    }
    Ok(o)
}

/// row e uma linha do historico.
pub fn row(a: &App, id: &str, who: &str) -> Result<Value, String> {
    let m = game(a, id)?;
    let Some(p) = m.info.p.iter().find(|p| p.puuid == who).filter(|_| shows(&m)) else { return Ok(json!({"id": id, "skip": true})) };
    let role = pos_letter(&p.pos);
    let opp = m.info.p.iter().find(|o| o.team != p.team && !role.is_empty() && pos_letter(&o.pos) == role).map(|o| o.champ.to_lowercase());
    let team: i64 = m.info.p.iter().filter(|o| o.team == p.team).map(|o| o.k).sum();
    Ok(json!({
        "id": id, "when": m.info.creation, "dur": m.info.duration, "queue": m.info.queue, "name": name(p), "champ": p.champ.to_lowercase(), "role": role, "opp": opp,
        "win": p.win, "remake": p.remake || m.info.duration < 300, "k": p.k, "d": p.d, "a": p.a, "cs": p.cs(), "kp": if team > 0 { (p.k + p.a) as f64 / team as f64 } else { 0.0 },
        "items": p.items(), "spells": spell_key(p.s1, p.s2)
    }))
}

/// board e o placar completo, com os jogadores clicaveis.
pub fn board(a: &App, id: &str) -> Result<Value, String> {
    let m = game(a, id)?;
    if !shows(&m) {
        return Err("Partidas personalizadas não aparecem aqui.".into());
    }
    let mut teams: Vec<(i64, Vec<&Participant>)> = Vec::new();
    for p in &m.info.p {
        match teams.iter_mut().find(|t| t.0 == p.team) {
            Some(t) => t.1.push(p),
            None => teams.push((p.team, vec![p])),
        }
    }
    let me = a.lock().me.puuid.clone();
    let t: Vec<Value> = teams
        .iter()
        .map(|(id, v)| {
            let l: Vec<Value> = v
                .iter()
                .map(|p| {
                    json!({"id": p.puuid, "name": name(p), "me": p.puuid == me, "champ": p.champ.to_lowercase(), "role": pos_letter(&p.pos), "k": p.k, "d": p.d, "a": p.a, "cs": p.cs(),
                    "gold": p.gold, "dmg": p.dmg, "vision": p.vision, "items": p.items(), "spells": spell_key(p.s1, p.s2), "runes": p.runes()})
                })
                .collect();
            json!({"id": id, "win": v.iter().any(|p| p.win), "k": v.iter().map(|p| p.k).sum::<i64>(), "gold": v.iter().map(|p| p.gold).sum::<i64>(), "players": l})
        })
        .collect();
    // os jogadores de outro servidor aparecem, mas nao abrem: a busca e no servidor da pessoa
    let open = a.lock().cfg.platform.eq_ignore_ascii_case(cut(id, '_').0);
    Ok(json!({"id": id, "when": m.info.creation, "dur": m.info.duration, "queue": m.info.queue, "teams": t, "open": open}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(q: i64) -> Match {
        serde_json::from_value(json!({"metadata": {"matchId": "BR1_9"}, "info": {"queueId": q, "gameDuration": 1800, "mapId": 11, "participants": [
            {"puuid": "a", "teamId": 100, "championName": "Ashe", "teamPosition": "BOTTOM", "kills": 3, "assists": 5, "win": true, "riotIdGameName": "Krul", "riotIdTagline": "BR1", "goldEarned": 900},
            {"puuid": "b", "teamId": 200, "championName": "Ezreal", "teamPosition": "BOTTOM", "kills": 1, "deaths": 3},
            {"puuid": "c", "teamId": 100, "championName": "Lulu", "teamPosition": "UTILITY", "kills": 1, "win": true}]}})).unwrap()
    }
    #[test]
    fn linha_e_placar() {
        let d = crate::lp::app::tests::temp("gente");
        let a = App::new(&d);
        keep(&a.games, "BR1_9", Arc::new(m(420)));
        keep(&a.games, "BR1_0", Arc::new(m(0)));
        let r = row(&a, "BR1_9", "a").unwrap();
        assert!(r["champ"] == "ashe" && r["opp"] == "ezreal" && r["kp"] == 2.0 && r["name"] == "Krul#BR1", "{r}");
        assert_eq!(row(&a, "BR1_9", "zz").unwrap()["skip"], true);
        // personalizada nunca aparece, nem na lista nem no placar
        assert_eq!(row(&a, "BR1_0", "a").unwrap()["skip"], true);
        assert!(board(&a, "BR1_0").is_err());
        let b = board(&a, "BR1_9").unwrap();
        assert!(b["teams"][0]["gold"] == 900 && b["teams"][0]["players"].as_array().unwrap().len() == 2);
        assert!(player(&a, "a", "ashe", true, 0).is_err()); // sem chave
        for i in 0..KEEP + 5 {
            keep(&a.games, &format!("X{i}"), Arc::new(Match::default()));
        }
        assert_eq!(lock(&a.games).m.len(), KEEP);
        let _ = std::fs::remove_dir_all(d);
    }
}
