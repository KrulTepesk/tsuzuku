//! O resumo completo de uma partida sua: comparacao, fases, mortes, objetivos e o seu caminho.
//! Tudo sai da partida e da linha do tempo que a Riot publica depois que ela acaba.

use crate::lp::agg::pos_letter;
use crate::lp::report::Report;
use crate::lp::riot::{Event, Match, Participant, Timeline};
use crate::lp::util::nz;
use serde::{Deserialize, Serialize};

pub const DEEP_VERSION: i64 = 2; // 2: a hora em que a partida comecou
/// Quanto dura "logo depois" de uma morte.
const AFTER: i64 = 60_000;
/// Distancia de quem ainda participa de uma luta.
const NEAR: f64 = 4000.0;

/// Os numeros de um jogador na partida.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Tot {
    pub gold: i64,
    pub level: i64,
    pub cs: i64,
    pub k: i64,
    pub d: i64,
    pub a: i64,
    pub kp: f64,
    pub dmg: i64,
    pub share: f64, // parte do dano do time
    pub taken: i64,
    pub mitigated: i64,
    pub heal: i64,
    pub shield: i64,
    pub cc: i64,
    pub dead: i64,
    pub turrets: i64,
    pub vision: i64,
    pub wards: i64,
    pub cleared: i64,
    pub pinks: i64,
    pub solo: i64,
    pub plates: i64,
}

/// Um trecho da partida. `gold` e `xp` sao quanto a sua diferenca mudou nele.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Phase {
    pub a: i64,
    pub b: i64,
    pub gold: i64,
    pub xp: i64,
    pub team: i64,
    pub cs: f64,
    pub ocs: f64,
    pub dmg: f64,
    pub odmg: f64,
    pub k: i64,
    pub d: i64,
    pub ass: i64,
    pub kills: i64, // abates do seu time
}

/// O que um dos times ganhou: "torre", "placa", "dragao", "barao", "arauto", "larva", "anciao", "inibidor".
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Got {
    pub what: String,
    pub n: i64,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct DeathX {
    pub t: i64,
    pub zone: String,
    pub gap: i64,  // ouro de quem matou menos o seu
    pub lvl: i64,  // nivel de quem matou menos o seu
    pub jg: bool,  // o cacador deles estava na jogada
    pub side: bool, // no lado inimigo do mapa
    pub back: i64, // abates do seu time perto daquele momento
    #[serde(deserialize_with = "nz")]
    pub lost: Vec<Got>,
    #[serde(deserialize_with = "nz")]
    pub gain: Vec<Got>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Obj {
    pub t: i64,
    pub what: String,
    pub sub: String,
    pub n: i64,
    pub us: bool,
    pub part: bool, // voce fez ou ajudou
    pub alive: bool,
    pub near: bool,
    pub zone: String, // onde voce estava
}

/// Um ponto do grafico: seus abates, assistencias e mortes, objetivos e torres.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Mark {
    pub t: i64,
    pub k: String,
    pub us: bool,
}

/// Uma virada: quanto o ouro do time mudou no trecho e o que aconteceu nele.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Swing {
    pub a: i64,
    pub b: i64,
    pub gold: i64,
    pub kills: i64,
    pub deaths: i64,
    pub k: i64, // voce
    pub d: i64,
    pub ass: i64,
    #[serde(deserialize_with = "nz")]
    pub ours: Vec<Got>,
    #[serde(deserialize_with = "nz")]
    pub theirs: Vec<Got>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Quest {
    pub t: i64,
    pub exact: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Deep {
    pub v: i64,
    pub start: i64, // quando o relogio da partida comecou, em milissegundos
    pub me: Tot,
    pub opp: Tot,
    #[serde(deserialize_with = "nz")]
    pub xp: Vec<i64>, // diferenca por minuto contra o oponente
    #[serde(deserialize_with = "nz")]
    pub team: Vec<i64>, // diferenca de ouro entre os times
    #[serde(deserialize_with = "nz")]
    pub cs: Vec<i64>,
    #[serde(deserialize_with = "nz")]
    pub ocs: Vec<i64>,
    #[serde(deserialize_with = "nz")]
    pub path: Vec<[i64; 2]>,
    #[serde(deserialize_with = "nz")]
    pub zones: Vec<String>, // onde voce estava em cada minuto; vazio quando morto
    #[serde(deserialize_with = "nz")]
    pub phases: Vec<Phase>,
    #[serde(deserialize_with = "nz")]
    pub deaths: Vec<DeathX>,
    #[serde(deserialize_with = "nz")]
    pub objs: Vec<Obj>,
    #[serde(deserialize_with = "nz")]
    pub marks: Vec<Mark>,
    #[serde(deserialize_with = "nz")]
    pub swings: Vec<Swing>,
    pub quest: Option<Quest>,
    #[serde(deserialize_with = "nz")]
    pub away: Vec<i64>, // minutos fora da rota antes dos 15
    pub out: i64,       // abates e assistencias fora da rota antes dos 15
    pub early: i64,     // abates e assistencias antes dos 15
    pub team_early: i64,
    #[serde(deserialize_with = "nz")]
    pub alone: Vec<i64>, // suporte: mortes do atirador com voce longe, em segundos, antes dos 15
}

/// Em que parte do mapa fica um ponto: "bot", "mid", "top", "rio", "nossa" ou "deles" (selva),
/// "base" ou "base deles". As rotas nao dependem do lado.
pub fn zone(x: i64, y: i64, blue: bool) -> &'static str {
    let low = x < 4200 && y < 4200;
    if low || x > 10_600 && y > 10_600 {
        return if low == blue { "base" } else { "base deles" };
    }
    if x - y > 4000 && (y < 2900 || x > 12_000) {
        return "bot";
    }
    if y - x > 4000 && (x < 2900 || y > 12_000) {
        return "top";
    }
    if (x - y).abs() < 1700 {
        return "mid";
    }
    if (x + y - 14_900).abs() < 1900 {
        return "rio";
    }
    if (x + y < 14_900) == blue { "nossa" } else { "deles" }
}

/// Longe da propria rota. Folgado de proposito: por sentinela no rio nao e sair da rota.
fn off_lane(role: &str, x: i64, y: i64) -> bool {
    match role {
        "T" => y - x < 5500,
        "M" => (x - y).abs() > 3200,
        "B" | "S" => x - y < 5500,
        _ => false,
    }
}

fn dist(a: (i64, i64), b: (i64, i64)) -> f64 {
    ((a.0 - b.0) as f64).hypot((a.1 - b.1) as f64)
}

/// Quem perdeu a torre. A posicao decide: a Riot ja publicou esse campo trocado nas placas.
fn owner(e: &Event) -> i64 {
    match e.pos.x + e.pos.y {
        0 => e.owner,
        s if s < 14_900 => 100,
        _ => 200,
    }
}

/// O que o evento deu, e para que time.
fn prize(e: &Event) -> Option<(&'static str, i64)> {
    let other = |t: i64| if t == 100 { 200 } else { 100 };
    match e.kind.as_str() {
        "BUILDING_KILL" => Some((if e.building.contains("INHIBITOR") { "inibidor" } else { "torre" }, other(owner(e)))),
        "TURRET_PLATE_DESTROYED" => Some(("placa", other(owner(e)))),
        "ELITE_MONSTER_KILL" if e.team == 100 || e.team == 200 => Some((
            match e.monster.as_str() {
                "DRAGON" if e.sub.contains("ELDER") => "anciao",
                "DRAGON" => "dragao",
                "BARON_NASHOR" => "barao",
                "RIFTHERALD" => "arauto",
                "HORDE" => "larva",
                _ => return None,
            },
            e.team,
        )),
        _ => None,
    }
}

fn push(v: &mut Vec<Got>, what: &str) {
    match v.iter_mut().find(|g| g.what == what) {
        Some(g) => g.n += 1,
        None => v.push(Got { what: what.into(), n: 1 }),
    }
}

fn tot(p: &Participant, team: &[&Participant]) -> Tot {
    let (k, d) = team.iter().fold((0, 0), |a, x| (a.0 + x.k, a.1 + x.dmg));
    let part = |a: i64, b: i64| if b > 0 { a as f64 / b as f64 } else { 0.0 };
    Tot {
        gold: p.gold,
        level: p.level,
        cs: p.cs(),
        k: p.k,
        d: p.d,
        a: p.a,
        kp: part(p.k + p.a, k),
        dmg: p.dmg,
        share: part(p.dmg, d),
        taken: p.taken,
        mitigated: p.mitigated,
        heal: p.heal,
        shield: p.shield,
        cc: p.cc,
        dead: p.dead,
        turrets: p.turrets,
        vision: p.vision,
        wards: p.wards,
        cleared: p.cleared,
        pinks: p.pinks,
        solo: p.ch.solo as i64,
        plates: p.ch.plates as i64,
    }
}

/// Segundos para renascer em cada nivel, antes do aumento por tempo de jogo.
const RESPAWN: [f64; 18] = [10., 10., 12., 12., 14., 16., 20., 25., 28., 32.5, 35., 37.5, 40., 42.5, 45., 47.5, 50., 52.5];

/// Os intervalos em que a pessoa estava morta. A soma e ajustada ao tempo morto que a Riot informa.
fn dead_spans(at: &[(i64, i64)], total: i64) -> Vec<(i64, i64)> {
    let raw: Vec<f64> = at.iter().map(|(t, l)| RESPAWN[(*l - 1).clamp(0, 17) as usize] * (1.0 + ((*t as f64 / 60_000.0 - 15.0).max(0.0) * 0.017).min(0.5))).collect();
    let sum: f64 = raw.iter().sum();
    let k = if sum > 0.0 && total > 0 { (total as f64 / sum).clamp(0.6, 1.6) } else { 1.0 };
    at.iter().zip(raw).map(|((t, _), s)| (*t, *t + (s * k * 1000.0) as i64)).collect()
}

pub fn build(m: &Match, tl: Option<&Timeline>, puuid: &str) -> Option<Deep> {
    let ps = &m.info.p;
    let me = ps.iter().find(|p| p.puuid == puuid)?;
    let op = ps.iter().find(|p| p.team != me.team && p.pos == me.pos)?;
    let team = |t: i64| ps.iter().filter(|p| p.team == t).collect::<Vec<_>>();
    let mut o = Deep { v: DEEP_VERSION, start: m.info.start, me: tot(me, &team(me.team)), opp: tot(op, &team(op.team)), ..Default::default() };
    let Some(fr) = tl.map(|t| &t.info.frames).filter(|f| f.len() > 5) else { return Some(o) };
    let (blue, role) = (me.team == 100, pos_letter(&me.pos));
    let ours = |id: i64| ps.iter().any(|p| p.id == id && p.team == me.team);
    let theirs = |id: i64| ps.iter().any(|p| p.id == id && p.team != me.team);
    let last = fr.len() - 1;
    let at = |t: i64| ((t / 60_000).max(0) as usize).min(last);
    for f in fr {
        let (a, b) = (f.of(me.id), f.of(op.id));
        o.xp.push(a.xp - b.xp);
        o.team.push(ps.iter().map(|p| f.of(p.id).gold * if p.team == me.team { 1 } else { -1 }).sum());
        o.cs.push(a.minions + a.jungle);
        o.ocs.push(b.minions + b.jungle);
        o.path.push([a.pos.x, a.pos.y]);
    }
    let ev: Vec<&Event> = fr.iter().flat_map(|f| &f.events).collect();
    let kills: Vec<&&Event> = ev.iter().filter(|e| e.kind == "CHAMPION_KILL").collect();
    let mine = |e: &Event| e.killer == me.id || e.assists.contains(&me.id);

    let spans = dead_spans(&kills.iter().filter(|e| e.victim == me.id).map(|e| (e.t, fr[at(e.t)].of(me.id).level.max(1))).collect::<Vec<_>>(), me.dead);
    let dead = |t: i64| spans.iter().any(|(a, b)| t > *a && t < *b);
    o.zones = o.path.iter().enumerate().map(|(i, p)| if dead(i as i64 * 60_000) { String::new() } else { zone(p[0], p[1], blue).into() }).collect();

    // fases
    let end = last as i64;
    for (a, b) in [(0, 14), (14, 25), (25, i64::MAX)] {
        let b = b.min(end);
        if b - a < 3 {
            // um resto curto entra na fase anterior
            if let Some(p) = o.phases.last_mut().filter(|_| b > a) {
                p.b = b;
            }
            continue;
        }
        o.phases.push(Phase { a, b, ..Default::default() });
    }
    let gold = |i: usize| fr[i].of(me.id).gold - fr[i].of(op.id).gold;
    let lastp = o.phases.len().saturating_sub(1);
    for (n, p) in o.phases.iter_mut().enumerate() {
        let (a, b, d) = (p.a as usize, p.b as usize, (p.b - p.a) as f64);
        let rate = |id: i64, f: &dyn Fn(crate::lp::riot::PFrame) -> i64| (f(fr[b].of(id)) - f(fr[a].of(id))) as f64 / d;
        (p.gold, p.xp, p.team) = (gold(b) - gold(a), o.xp[b] - o.xp[a], o.team[b] - o.team[a]);
        (p.cs, p.ocs) = (rate(me.id, &|f| f.minions + f.jungle), rate(op.id, &|f| f.minions + f.jungle));
        (p.dmg, p.odmg) = (rate(me.id, &|f| f.dmg.champs), rate(op.id, &|f| f.dmg.champs));
        for e in &kills {
            if e.t < p.a * 60_000 || e.t >= p.b * 60_000 && n < lastp {
                continue;
            }
            p.k += (e.killer == me.id) as i64;
            p.ass += e.assists.contains(&me.id) as i64;
            p.d += (e.victim == me.id) as i64;
            p.kills += theirs(e.victim) as i64;
        }
    }

    // mortes
    let jg = |e: &Event| ps.iter().any(|p| p.team != me.team && pos_letter(&p.pos) == "J" && (e.killer == p.id || e.assists.contains(&p.id)));
    for e in kills.iter().filter(|e| e.victim == me.id) {
        let (a, b) = (fr[at(e.t)].of(e.killer), fr[at(e.t)].of(me.id));
        let mut d = DeathX { t: e.t / 1000, zone: zone(e.pos.x, e.pos.y, blue).into(), jg: jg(e), side: if blue { e.pos.x + e.pos.y > 15_800 } else { e.pos.x + e.pos.y < 13_800 }, ..Default::default() };
        if theirs(e.killer) {
            (d.gap, d.lvl) = (a.gold - b.gold, a.level - b.level);
        }
        d.back = kills.iter().filter(|x| theirs(x.victim) && x.t >= e.t - 10_000 && x.t <= e.t + 15_000).count() as i64;
        for x in ev.iter().filter(|x| x.t > e.t && x.t <= e.t + AFTER) {
            if let Some((w, t)) = prize(x) {
                push(if t == me.team { &mut d.gain } else { &mut d.lost }, w);
            }
        }
        o.deaths.push(d);
    }

    // objetivos: as larvas caem juntas e viram uma linha so
    for e in ev.iter().filter(|e| e.kind == "ELITE_MONSTER_KILL") {
        let Some((w, t)) = prize(e) else { continue };
        let us = t == me.team;
        if let Some(x) = o.objs.last_mut().filter(|x| w == "larva" && x.what == w && x.us == us && e.t / 1000 - x.t < 60) {
            x.n += 1;
            x.part |= mine(e);
            continue;
        }
        let i = at(e.t);
        let here = |i: usize| fr.get(i).map(|f| f.of(me.id).pos).map_or(f64::MAX, |p| dist((p.x, p.y), (e.pos.x, e.pos.y)));
        let part = mine(e);
        let p = fr[if e.t % 60_000 > 30_000 { (i + 1).min(last) } else { i }].of(me.id).pos;
        o.objs.push(Obj {
            t: e.t / 1000,
            what: w.into(),
            sub: e.sub.clone(),
            n: 1,
            us,
            part,
            alive: part || !dead(e.t),
            near: part || !dead(e.t) && e.pos.x > 0 && here(i).min(here(i + 1)) < NEAR,
            zone: zone(p.x, p.y, blue).into(),
        });
    }

    // o que aparece no grafico
    for e in &ev {
        let k = match e.kind.as_str() {
            "CHAMPION_KILL" if e.killer == me.id => "abate",
            "CHAMPION_KILL" if e.victim == me.id => "morte",
            "CHAMPION_KILL" if e.assists.contains(&me.id) => "assist",
            _ => match prize(e) {
                Some(("placa", _)) | None => continue,
                Some((w, t)) => {
                    if !o.marks.last().is_some_and(|m| w == "larva" && m.k == w && m.us == (t == me.team) && e.t / 1000 - m.t < 60) {
                        o.marks.push(Mark { t: e.t / 1000, k: w.into(), us: t == me.team });
                    }
                    continue;
                }
            },
        };
        o.marks.push(Mark { t: e.t / 1000, k: k.into(), us: k != "morte" });
    }
    o.swings = swings(&o.team, me.win, |a, b| {
        let mut s = Swing { a, b, ..Default::default() };
        for e in ev.iter().filter(|e| e.t >= a * 60_000 && e.t < b * 60_000) {
            if e.kind == "CHAMPION_KILL" {
                s.kills += theirs(e.victim) as i64;
                s.deaths += ours(e.victim) as i64;
                s.k += (e.killer == me.id) as i64;
                s.d += (e.victim == me.id) as i64;
                s.ass += e.assists.contains(&me.id) as i64;
            } else if let Some((w, t)) = prize(e) {
                push(if t == me.team { &mut s.ours } else { &mut s.theirs }, w);
            }
        }
        s
    });

    // antes dos 15
    let early = 15.min(end);
    o.away = (3..early).filter(|i| !["", "base"].contains(&o.zones[*i as usize].as_str()) && off_lane(role, o.path[*i as usize][0], o.path[*i as usize][1])).collect();
    for e in kills.iter().filter(|e| e.t < early * 60_000) {
        o.team_early += theirs(e.victim) as i64;
        if mine(e) {
            o.early += 1;
            o.out += off_lane(role, e.pos.x, e.pos.y) as i64;
        }
    }
    if let Some(adc) = ps.iter().find(|p| role == "S" && p.team == me.team && pos_letter(&p.pos) == "B") {
        for e in kills.iter().filter(|e| e.victim == adc.id && e.t < early * 60_000) {
            let i = at(e.t);
            let far = |i: usize| fr.get(i).map(|f| f.of(me.id).pos).is_none_or(|p| dist((p.x, p.y), (e.pos.x, e.pos.y)) > 4500.0);
            if !dead(e.t) && far(i) && far(i + 1) {
                o.alone.push(e.t / 1000);
            }
        }
    }
    o.quest = quest(role, me, fr, &ev, &o.zones);
    Some(o)
}

/// Uma linha da comparacao: voce, seu oponente e a sua media na mesma rota.
#[derive(Serialize, Debug)]
pub struct Row {
    pub id: &'static str,
    pub label: &'static str,
    pub me: f64,
    pub opp: f64,
    pub avg: Option<f64>,
    pub lower: bool, // menos e melhor
    pub fmt: &'static str, // "0", "1", "%", "t" (minutos e segundos)
}

type Take = fn(&Tot, f64) -> f64;
const ROWS: [(&str, &str, &str, bool, &str, Take); 15] = [
    ("cs", "Farm por minuto", "TJMB", false, "1", |t, m| t.cs as f64 / m),
    ("gold", "Ouro por minuto", "", false, "0", |t, m| t.gold as f64 / m),
    ("level", "Nível no fim", "", false, "0", |t, _| t.level as f64),
    ("dmg", "Dano por minuto", "", false, "0", |t, m| t.dmg as f64 / m),
    ("share", "Parte do dano do time", "TJMB", false, "%", |t, _| t.share),
    ("kp", "Participação nos abates", "", false, "%", |t, _| t.kp),
    ("hs", "Cura e escudo por minuto", "S", false, "0", |t, m| (t.heal + t.shield) as f64 / m),
    ("cc", "Segundos de controle", "S", false, "0", |t, _| t.cc as f64),
    ("taken", "Dano recebido por minuto", "TJS", false, "0", |t, m| t.taken as f64 / m),
    ("turrets", "Dano em torres", "TJMB", false, "0", |t, _| t.turrets as f64),
    ("d", "Mortes", "", true, "0", |t, _| t.d as f64),
    ("dead", "Tempo morto", "", true, "t", |t, _| t.dead as f64),
    ("vision", "Visão por minuto", "", false, "1", |t, m| t.vision as f64 / m),
    ("cleared", "Sentinelas tiradas", "", false, "0", |t, _| t.cleared as f64),
    ("pinks", "Sentinelas de controle", "", false, "0", |t, _| t.pinks as f64),
];

/// compare poe a partida ao lado do oponente e da media das suas 20 anteriores na rota.
pub fn compare(r: &Report, rs: &[&Report]) -> (Vec<Row>, usize) {
    let Some(d) = r.deep.as_deref() else { return (vec![], 0) };
    let m = r.mins().max(1.0);
    let prev: Vec<(&Tot, f64)> = rs.iter().filter(|x| x.when < r.when && x.role == r.role).filter_map(|x| Some((&x.deep.as_deref()?.me, x.mins().max(1.0)))).take(20).collect();
    let n = prev.len();
    let rows = ROWS.iter().filter(|x| x.2.is_empty() || x.2.contains(r.role.as_str())).map(|(id, label, _, lower, fmt, f)| Row {
        id,
        label,
        me: f(&d.me, m),
        opp: f(&d.opp, m),
        avg: (n >= 5).then(|| prev.iter().map(|(t, m)| f(t, *m)).sum::<f64>() / n as f64),
        lower: *lower,
        fmt,
    });
    (rows.filter(|x| x.me != 0.0 || x.opp != 0.0).collect(), n)
}

/// As tres maiores viradas de ouro do time, sem se sobrepor. As que explicam o resultado valem mais.
fn swings(team: &[i64], win: bool, tell: impl Fn(i64, i64) -> Swing) -> Vec<Swing> {
    const SPAN: usize = 3;
    let mut c: Vec<(f64, usize, i64)> = (SPAN..team.len()).map(|i| (i, team[i] - team[i - SPAN])).filter(|(_, d)| d.abs() >= 1000).map(|(i, d)| (d.abs() as f64 * if (d > 0) == win { 1.5 } else { 1.0 }, i, d)).collect();
    c.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut used: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for (_, i, d) in c {
        if used.iter().any(|u| u.abs_diff(i) < SPAN) {
            continue;
        }
        used.push(i);
        let mut s = tell((i - SPAN) as i64, i as i64);
        s.gold = d;
        out.push(s);
        if out.len() == 3 {
            break;
        }
    }
    out.sort_by_key(|s| s.a);
    out
}

/// Quando a missao de rota acabou. Se a Riot publicar o momento, usa ele; o item de suporte tambem
/// mostra. No bot e no mid, sem isso, soma os pontos pelas regras do jogo: e uma estimativa.
fn quest(role: &str, me: &Participant, fr: &[crate::lp::riot::Frame], ev: &[&Event], zones: &[String]) -> Option<Quest> {
    if let Some(e) = ev.iter().find(|e| e.kind.contains("QUEST") && !e.kind.contains("START") && (e.part == me.id || e.killer == me.id)) {
        return Some(Quest { t: e.t / 1000, exact: true });
    }
    if role == "S" {
        return ev.iter().find(|e| e.part == me.id && matches!(e.item, 3867 | 3869 | 3870 | 3871 | 3876 | 3877) && e.kind == "ITEM_PURCHASED").map(|e| Quest { t: e.t / 1000, exact: true });
    }
    let (lane, cs, take, dmg) = match role {
        "B" => ("bot", 3.0, 15.0, 0.0),
        "M" => ("mid", 2.0, 25.0, 0.02),
        _ => return None,
    };
    let (mut pts, mut credit) = (0.0, 0.0f64);
    for i in 1..fr.len() {
        let (a, b) = (fr[i - 1].of(me.id), fr[i].of(me.id));
        let here = [&zones[i - 1], &zones[i]].iter().any(|z| *z == lane);
        // cada 2 minutos na rota pagam 1 fora sem perder pontos
        let full = here || credit >= 1.0;
        credit = if here { (credit + 0.5).min(3.0) } else { (credit - 1.0).max(0.0) };
        let k = if full { 1.0 } else { 0.25 };
        let mut g = if i == 1 { 0.0 } else if here { 90.0 } else { 20.0 };
        g += (b.minions - a.minions) as f64 * cs * k + (b.dmg.champs - a.dmg.champs) as f64 * dmg;
        for e in ev.iter().filter(|e| (e.t / 60_000) as usize == i - 1 && (e.killer == me.id || e.assists.contains(&me.id))) {
            g += match e.kind.as_str() {
                "CHAMPION_KILL" => take,
                "BUILDING_KILL" => 50.0 * k,
                "TURRET_PLATE_DESTROYED" => 40.0,
                "ELITE_MONSTER_KILL" => 30.0,
                _ => 0.0,
            };
        }
        if pts + g >= 1350.0 {
            return Some(Quest { t: ((i - 1) as f64 * 60.0 + (1350.0 - pts) / g * 60.0) as i64, exact: false });
        }
        pts += g;
    }
    None
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::{json, Value};

    /// Uma partida de mentira de 30 minutos. `me` diz a rota de quem olha.
    pub fn game(role: &str, blue: bool, f: impl Fn(&mut Vec<Vec<Value>>, &mut dyn FnMut(usize, i64, i64, i64))) -> Deep {
        const POS: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY"];
        const LUG: [(i64, i64); 5] = [(1500, 12500), (6000, 8800), (7400, 7400), (13000, 2300), (12600, 1900)];
        let k = "TJMBS".find(role).unwrap() + if blue { 0 } else { 5 };
        let ps: Vec<Value> = (0..10).map(|i| json!({"puuid": if i == k { "eu".into() } else { format!("p{i}") }, "participantId": i + 1, "teamId": if i < 5 { 100 } else { 200 }, "championName": format!("C{i}"), "teamPosition": POS[i % 5], "win": i < 5, "deaths": 1, "totalTimeSpentDead": 30, "totalDamageDealtToChampions": 1000})).collect();
        let mut pos: Vec<Vec<(i64, i64)>> = (0..31).map(|_| (0..10).map(|i| LUG[i % 5]).collect()).collect();
        let mut ev: Vec<Vec<Value>> = vec![vec![]; 31];
        f(&mut ev, &mut |m, id, x, y| pos[m][id as usize - 1] = (x, y));
        let fr: Vec<Value> = (0..31).map(|m| {
            let pf: serde_json::Map<String, Value> = (0..10).map(|i| ((i + 1).to_string(), json!({"totalGold": 500 + m as i64 * 400, "xp": m * 300, "level": 1 + m / 3, "minionsKilled": m * 7, "position": {"x": pos[m][i].0, "y": pos[m][i].1}, "damageStats": {"totalDamageDoneToChampions": m * 500}}))).collect();
            json!({"participantFrames": pf, "events": ev[m]})
        }).collect();
        let m: Match = serde_json::from_value(json!({"info": {"gameDuration": 1800, "participants": ps}})).unwrap();
        let t: Timeline = serde_json::from_value(json!({"info": {"frames": fr}})).unwrap();
        build(&m, Some(&t), "eu").unwrap()
    }
    pub fn kill(t: i64, killer: i64, victim: i64, help: &[i64], x: i64, y: i64) -> Value {
        json!({"type": "CHAMPION_KILL", "timestamp": t * 1000, "killerId": killer, "victimId": victim, "assistingParticipantIds": help, "position": {"x": x, "y": y}})
    }

    #[test]
    fn lugares_do_mapa() {
        for (x, y, z) in [(13307, 2476, "bot"), (11713, 1062, "bot"), (12458, 4524, "bot"), (7400, 7400, "mid"), (1500, 12500, "top"), (5000, 10400, "rio"), (9900, 4400, "rio"), (1000, 1000, "base"), (14000, 14000, "base deles"), (4000, 7800, "nossa"), (10800, 7200, "deles")] {
            assert_eq!(zone(x, y, true), z, "{x} {y}");
        }
        assert_eq!((zone(1000, 1000, false), zone(4000, 7800, false), zone(13307, 2476, false)), ("base deles", "deles", "bot"));
    }

    #[test]
    fn morte_com_contexto() {
        let d = game("B", true, |ev, _| {
            // morre para dois no bot, cai a torre do bot azul e o dragao; o time mata um na troca
            ev[10].push(kill(590, 9, 4, &[7], 12000, 1500));
            ev[10].push(kill(598, 5, 10, &[], 12000, 1500));
            ev[11].push(json!({"type": "BUILDING_KILL", "timestamp": 620_000, "teamId": 100, "buildingType": "TOWER_BUILDING", "position": {"x": 10504, "y": 1029}}));
            ev[11].push(json!({"type": "ELITE_MONSTER_KILL", "timestamp": 640_000, "killerTeamId": 200, "monsterType": "DRAGON", "monsterSubType": "FIRE_DRAGON", "position": {"x": 9866, "y": 4414}}));
            ev[12].push(json!({"type": "BUILDING_KILL", "timestamp": 700_000, "teamId": 100, "position": {"x": 981, "y": 10441}}));
        });
        let x = &d.deaths[0];
        assert!(d.deaths.len() == 1 && x.zone == "bot" && x.jg && x.back == 1 && !x.side && x.gap == 0);
        assert_eq!(x.lost, vec![Got { what: "torre".into(), n: 1 }, Got { what: "dragao".into(), n: 1 }], "so o primeiro minuto conta");
        assert!(x.gain.is_empty());
        let o = &d.objs[0];
        assert!(o.what == "dragao" && !o.us && !o.part && o.alive, "renasce em 30 s: ja estava vivo aos 10:40");
    }

    #[test]
    fn vermelho_e_azul_iguais() {
        for blue in [true, false] {
            let id = if blue { 4 } else { 9 };
            let d = game("B", blue, |ev, _| ev[10].push(kill(590, if blue { 9 } else { 4 }, id, &[], 13000, 2300)));
            assert!(d.deaths[0].zone == "bot" && d.away.is_empty() && d.zones[8] == "bot", "{blue}");
        }
    }

    #[test]
    fn larvas_juntas_e_perto() {
        let d = game("M", true, |ev, go| {
            for t in [480, 485, 490] {
                ev[8].push(json!({"type": "ELITE_MONSTER_KILL", "timestamp": t * 1000, "killerId": 2, "killerTeamId": 100, "monsterType": "HORDE", "position": {"x": 5000, "y": 10400}}));
            }
            go(8, 3, 5600, 9500);
        });
        assert!(d.objs.len() == 1 && d.objs[0].n == 3 && d.objs[0].near && d.objs[0].us && !d.objs[0].part);
        assert!(d.marks.iter().filter(|m| m.k == "larva").count() == 1 && d.away == vec![8]);
    }

    #[test]
    fn fases_e_missao() {
        let d = game("B", true, |_, _| {});
        assert_eq!(d.phases.iter().map(|p| (p.a, p.b)).collect::<Vec<_>>(), [(0, 14), (14, 25), (25, 30)]);
        assert!((d.phases[0].cs - 7.0).abs() < 1e-9 && d.phases[0].gold == 0);
        // so na rota sao 90 por minuto; com 7 de farm por minuto, mais 21
        let q = d.quest.unwrap();
        assert!(!q.exact && (12 * 60..14 * 60).contains(&q.t), "{}", q.t);
        let d = game("B", true, |ev, _| ev[13].push(json!({"type": "ROLE_QUEST_COMPLETE", "timestamp": 750_000, "participantId": 4})));
        assert!(d.quest.unwrap().exact);
    }

    #[test]
    fn viradas() {
        let mut t = vec![0; 30];
        (10..30).for_each(|i| t[i] = 2500);
        (20..30).for_each(|i| t[i] = -1500);
        let s = swings(&t, false, |a, b| Swing { a, b, ..Default::default() });
        assert_eq!(s.iter().map(|s| s.gold).collect::<Vec<_>>(), [2500, -4000]);
        assert!(s[1].a < 20 && s[1].b >= 20);
    }

    #[test]
    fn suporte_longe_do_atirador() {
        let d = game("S", true, |ev, go| {
            ev[9].push(kill(530, 9, 4, &[], 13000, 2300));
            for m in 8..11 {
                go(m, 5, 7400, 7400);
            }
            ev[9].push(kill(535, 5, 8, &[], 7400, 7400));
            ev[4].push(kill(230, 9, 4, &[], 13000, 2300));
        });
        assert_eq!((d.alone.clone(), d.out, d.early, d.away.clone()), (vec![530], 1, 1, vec![8, 9, 10]));
    }
}
