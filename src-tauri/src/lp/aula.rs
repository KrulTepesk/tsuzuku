//! A aula da sua rota: as regras das tres aulas que a pessoa escolheu, conferidas em cada partida.
//! ADC (Titan), suporte (Dioud) e mid (SeeEl). O que a Riot nao informa aparece como "sem dado".

use crate::lp::deep::{Deep, DeathX};
use crate::lp::report::Report;
use serde::Serialize;
use std::collections::BTreeMap;

pub const OK: &str = "ok";
pub const NO: &str = "no";
pub const PART: &str = "part";
pub const NA: &str = "na";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub state: &'static str,
    pub text: String,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LessonStat {
    pub id: &'static str,
    pub title: &'static str,
    pub ok: i64,
    pub n: i64,
    pub ok_wr: Option<f64>, // so com 5 partidas ou mais de cada lado
    pub no_wr: Option<f64>,
}

/// A quem a aula pertence. Vazio quando nao ha aula para a rota.
pub fn teacher(role: &str) -> &'static str {
    match role {
        "B" => "Titan",
        "S" => "Dioud",
        "M" => "SeeEl",
        _ => "",
    }
}

fn clock(t: i64) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}
fn list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} e {z}", a.join(", ")),
    }
}
fn mins(v: &[i64]) -> String {
    list(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>())
}
fn thousands(v: i64) -> String {
    if v < 1000 { v.to_string() } else { format!("{}.{:03}", v / 1000, v % 1000) }
}
/// "1 morte" ou "3 mortes".
fn pl(n: i64, a: &str, b: &str) -> String {
    format!("{n} {}", if n == 1 { a } else { b })
}
fn place(z: &str) -> &'static str {
    match z {
        "bot" => "no bot",
        "mid" => "no mid",
        "top" => "no top",
        "rio" => "no rio",
        "nossa" => "na sua selva",
        "deles" => "na selva deles",
        "base deles" => "na base deles",
        _ => "na base",
    }
}

type Out = (&'static str, String);

/// Confere as regras em uma partida. `name` da o nome do campeao.
pub fn lessons(r: &Report, name: &dyn Fn(&str) -> String) -> Vec<Lesson> {
    let Some(d) = r.deep.as_deref().filter(|d| !d.zones.is_empty()) else { return vec![] };
    let l = |id, title, (state, text): Out| Lesson { id, title, state, text };
    let na = |t: &str| (NA, t.to_string());
    match r.role.as_str() {
        "B" => vec![
            l("sair", "Sair do bot por volta dos 13 minutos", leave_bot(d)),
            l("botmorte", "Não morrer no bot depois dos 14", late_bot_deaths(d)),
            l("forte", "Não lutar sozinho contra quem está mais forte", outmatched(r, d, name)),
            l("cego", "Só avançar sabendo onde os inimigos estão", blind(r, d)),
            l("dragao", "Disputar o dragão e o Arauto, ou trocar por torre", contest(d)),
            l("onda", "Empurrar a onda já sabendo o próximo passo", na("A Riot não informa o estado da onda.")),
        ],
        "S" => vec![
            l("rodar", "Rodar o mapa antes dos 15", roam(d)),
            l("sozinho", "Não deixar o atirador morrer sozinho", left_alone(d)),
            l("comeco", "Estar nas jogadas do começo", early(d)),
            l("visao", "Limpar a visão deles", clear_vision(d)),
            l("flash", "Voltar em quem está sem Flash", na("A Riot não informa quem estava sem Flash em cada momento.")),
            l("ondaadc", "Olhar a onda do atirador antes de sair", na("A Riot não informa o estado da onda.")),
        ],
        "M" => vec![
            l("farm", "Farm em primeiro lugar", farm(r)),
            l("empurra", "Empurrar a onda antes de sair", push_first(d)),
            l("cacador", "Saber onde está o caçador", jungler(d)),
            l("risco", "Não arriscar sem precisar", risk(d)),
            l("ritmo", "Manter o farm depois da rota", pace(r)),
            l("canhao", "Voltar à base na onda de canhão e guardar o Teleporte", na("A Riot não informa a onda nem o uso do Teleporte.")),
        ],
        _ => vec![],
    }
}

fn leave_bot(d: &Deep) -> Out {
    let end = d.zones.len() as i64 - 1;
    if end < 17 {
        return (NA, "A partida acabou antes de dar para medir.".into());
    }
    let bot: Vec<i64> = (14..=20.min(end)).filter(|i| d.zones[*i as usize] == "bot").collect();
    // a saida vale quando ela dura: dois minutos seguidos fora do bot
    let out = |i: i64| d.zones.get(i as usize).is_some_and(|z| !["bot", "", "base"].contains(&z.as_str()));
    let first = (9..end).find(|i| out(*i) && out(i + 1));
    let went = first.map(|i| format!("Saiu de vez aos {i} minutos e foi {}.", place(&d.zones[i as usize]).replace("no ", "para o ").replace("na ", "para a "))).unwrap_or_default();
    match bot.len() {
        0 => (OK, if went.is_empty() { "Entre os 14 e os 20 minutos você já não estava no bot.".into() } else { went }),
        1 | 2 => (PART, format!("Ainda estava no bot aos {} minutos.{}", mins(&bot), if went.is_empty() { String::new() } else { format!(" {went}") })),
        _ => (NO, format!("Ainda estava no bot aos {} minutos. Com a missão feita, o lugar do atirador é o mid.", mins(&bot))),
    }
}

fn late_bot_deaths(d: &Deep) -> Out {
    let v: Vec<String> = d.deaths.iter().filter(|x| x.t >= 840 && x.zone == "bot").map(|x| clock(x.t)).collect();
    if v.is_empty() { (OK, "Nenhuma morte no bot depois dos 14.".into()) } else { (NO, format!("{} no bot, aos {}.", pl(v.len() as i64, "morte", "mortes"), list(&v))) }
}

fn outmatched(r: &Report, d: &Deep, name: &dyn Fn(&str) -> String) -> Out {
    let v: Vec<String> = pairs(r, d)
        .filter(|(a, x)| a.n == 1 && (x.gap >= 1000 || x.lvl >= 2))
        .map(|(a, x)| format!("{} contra {}, com {}", clock(x.t), name(&a.by), if x.gap >= 1000 { format!("{} de ouro a mais", thousands(x.gap)) } else { format!("{} níveis a mais", x.lvl) }))
        .collect();
    if v.is_empty() { (OK, "Nenhuma morte de 1 contra 1 com ele bem na frente.".into()) } else { (NO, format!("Morreu sozinho aos {}.", v.join("; "))) }
}

fn pairs<'a>(r: &'a Report, d: &'a Deep) -> impl Iterator<Item = (&'a crate::lp::report::Death, &'a DeathX)> {
    r.deaths.iter().zip(&d.deaths)
}

fn blind(r: &Report, d: &Deep) -> Out {
    let v: Vec<String> = pairs(r, d).filter(|(a, x)| x.t >= 840 && x.side && a.n >= 2).map(|(_, x)| clock(x.t)).collect();
    if v.is_empty() { (OK, "Nenhuma morte para 2 ou mais no lado deles depois dos 14.".into()) } else { (NO, format!("Morreu para 2 ou mais no lado deles aos {}.", list(&v))) }
}

fn contest(d: &Deep) -> Out {
    let v: Vec<_> = d.objs.iter().filter(|o| !o.us && (720..1320).contains(&o.t) && (o.what == "dragao" || o.what == "arauto")).collect();
    if v.is_empty() {
        return (OK, "Eles não pegaram dragão nem Arauto entre os 12 e os 22.".into());
    }
    let paid = |t: i64| d.marks.iter().any(|m| m.us && ["torre", "inibidor", "arauto", "dragao", "barao"].contains(&m.k.as_str()) && m.t >= t - 45 && m.t <= t + 75);
    let bad: Vec<String> = v.iter().filter(|o| !o.near && !paid(o.t)).map(|o| format!("{} aos {}", if o.what == "dragao" { "dragão" } else { "Arauto" }, clock(o.t))).collect();
    if bad.is_empty() {
        (OK, "Nos que eles pegaram, você estava perto ou seu time levou algo em troca.".into())
    } else {
        (if bad.len() * 2 > v.len() { NO } else { PART }, format!("Você estava longe e seu time não levou nada em troca: {}.", list(&bad)))
    }
}

fn roam(d: &Deep) -> Out {
    let (n, out) = (d.away.len() as i64, d.out);
    let t = match (n, out) {
        (0, 0) => "Não saiu do bot antes dos 15.".into(),
        (0, _) => format!("Participou de {} fora do bot.", pl(out, "abate", "abates")),
        (_, 0) => format!("Saiu do bot aos {} minutos, mas nenhum abate veio disso.", mins(&d.away)),
        _ => format!("Esteve fora do bot aos {} minutos e participou de {} longe dele.", mins(&d.away), pl(out, "abate", "abates")),
    };
    (if out >= 1 { OK } else if n >= 2 { PART } else { NO }, t)
}

fn left_alone(d: &Deep) -> Out {
    let v: Vec<String> = d.alone.iter().map(|t| clock(*t)).collect();
    match v.len() {
        0 => (OK, "O atirador não morreu com você longe antes dos 15.".into()),
        n => (if n == 1 { PART } else { NO }, format!("O atirador morreu com você longe aos {}.", list(&v))),
    }
}

fn early(d: &Deep) -> Out {
    if d.team_early < 2 {
        return (NA, "Quase não houve abates antes dos 15.".into());
    }
    let p = d.early as f64 / d.team_early as f64;
    (if p >= 0.5 { OK } else if p >= 0.3 { PART } else { NO }, format!("Você participou de {} dos {} abates do time antes dos 15.", d.early, d.team_early))
}

fn clear_vision(d: &Deep) -> Out {
    let (a, b) = (d.me.cleared, d.opp.cleared);
    let s = if a >= b { OK } else if a * 10 >= b * 6 { PART } else { NO };
    (s, format!("Você tirou {} e o suporte deles, {b}. Comprou {} de controle.", pl(a, "sentinela", "sentinelas"), d.me.pinks))
}

fn farm(r: &Report) -> Out {
    if r.cs10 == 0 {
        return (NA, "A partida não chegou aos 10 minutos.".into());
    }
    let s = if r.csd10 >= -5 { OK } else if r.csd10 > -15 { PART } else { NO };
    let c = match r.csd10 {
        0 => "igual a ele".into(),
        n if n > 0 => format!("{n} a mais que ele"),
        n => format!("{} a menos que ele", -n),
    };
    (s, format!("{} de farm aos 10 minutos, {c}.", r.cs10))
}

fn push_first(d: &Deep) -> Out {
    if d.away.is_empty() {
        return (NA, "Você não saiu da rota antes dos 15.".into());
    }
    let gap = |i: usize| d.cs[i] - d.ocs[i];
    let mut bad = Vec::new();
    for i in d.away.iter().map(|i| *i as usize) {
        let (a, b) = (i.saturating_sub(1), (i + 1).min(d.cs.len() - 1));
        let paid = d.marks.iter().any(|m| (m.k == "abate" || m.k == "assist") && m.t >= a as i64 * 60 && m.t <= b as i64 * 60 + 30);
        if gap(b) - gap(a) <= -8 && !paid && bad.last() != Some(&(i as i64 - 1)) {
            bad.push(i as i64);
        }
    }
    if bad.is_empty() {
        (OK, format!("Saiu aos {} minutos sem perder farm à toa.", mins(&d.away)))
    } else {
        (if bad.len() == 1 { PART } else { NO }, format!("Aos {} minutos a saída custou 8 ou mais de farm e nenhum abate veio dela.", mins(&bad)))
    }
}

fn jungler(d: &Deep) -> Out {
    let v: Vec<String> = d.deaths.iter().filter(|x| x.t < 840 && x.jg).map(|x| clock(x.t)).collect();
    match v.len() {
        0 => (OK, "Nenhuma morte para o caçador antes dos 14.".into()),
        n => (if n == 1 { PART } else { NO }, format!("O caçador deles estava na sua morte aos {}.", list(&v))),
    }
}

fn risk(d: &Deep) -> Out {
    let v: Vec<String> = d.deaths.iter().filter(|x| x.side).map(|x| clock(x.t)).collect();
    match v.len() {
        0 => (OK, "Nenhuma morte no lado deles do mapa.".into()),
        n => (if n == 1 { PART } else { NO }, format!("{} no lado deles do mapa, aos {}.", pl(n as i64, "morte", "mortes"), list(&v))),
    }
}

fn pace(r: &Report) -> Out {
    if r.mins() < 22.0 || r.cs15 == 0 {
        return (NA, "A partida acabou antes de dar para medir.".into());
    }
    let (a, b) = (r.cs15 as f64 / 15.0, (r.cs - r.cs15) as f64 / (r.mins() - 15.0));
    let s = if b >= 0.9 * a { OK } else if b >= 0.7 * a { PART } else { NO };
    (s, format!("De {} por minuto até os 15 para {} depois.", format!("{a:.1}").replace('.', ","), format!("{b:.1}").replace('.', ",")))
}

/// Quantas vezes cada regra foi cumprida, e quanto voce vence quando cumpre e quando nao.
pub fn stats(rs: &[&Report], role: &str) -> Vec<LessonStat> {
    let mut m: BTreeMap<&str, ([i64; 2], [i64; 2])> = BTreeMap::new();
    let mut order: Vec<(&'static str, &'static str)> = Vec::new();
    for r in rs.iter().filter(|r| r.role == role) {
        for l in lessons(r, &|s| s.into()).into_iter().filter(|l| l.state != NA) {
            if !order.iter().any(|o| o.0 == l.id) {
                order.push((l.id, l.title));
            }
            let e = m.entry(l.id).or_default();
            let v = if l.state == OK { &mut e.0 } else { &mut e.1 };
            v[0] += 1;
            v[1] += r.win as i64;
        }
    }
    let wr = |v: [i64; 2]| v[1] as f64 / v[0] as f64;
    order.into_iter().map(|(id, title)| {
        let (a, b) = m[id];
        let both = a[0] >= 5 && b[0] >= 5;
        LessonStat { id, title, ok: a[0], n: a[0] + b[0], ok_wr: both.then(|| wr(a)), no_wr: both.then(|| wr(b)) }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lp::deep::{Mark, Obj, Tot};
    use crate::lp::report::Death;

    fn rep(role: &str, d: Deep) -> Report {
        Report { role: role.into(), dur: 1800, win: true, deaths: d.deaths.iter().map(|x| Death { t: x.t, by: "varus".into(), n: x.back.max(1), ..Default::default() }).collect(), deep: Some(Box::new(d)), ..Default::default() }
    }
    fn zones(f: impl Fn(i64) -> &'static str) -> Vec<String> {
        (0..31).map(|i| f(i).to_string()).collect()
    }
    fn of(r: &Report, id: &str) -> (String, String) {
        let v = lessons(r, &|s| s.to_uppercase());
        let l = v.iter().find(|l| l.id == id).unwrap();
        (l.state.into(), l.text.clone())
    }

    #[test]
    fn aula_do_atirador() {
        let mut d = Deep { zones: zones(|i| if i < 13 { "bot" } else { "mid" }), ..Default::default() };
        let r = rep("B", d.clone());
        assert_eq!(of(&r, "sair"), ("ok".into(), "Saiu de vez aos 13 minutos e foi para o mid.".into()));
        assert!(of(&r, "botmorte").0 == "ok" && of(&r, "onda").0 == "na" && of(&r, "dragao").0 == "ok");
        d.zones = zones(|i| if i < 18 { "bot" } else { "mid" });
        // `back` faz de conta de quantos mataram, so neste teste
        d.deaths = vec![DeathX { t: 953, zone: "bot".into(), gap: 1250, back: 1, ..Default::default() }, DeathX { t: 1184, zone: "bot".into(), side: true, back: 3, ..Default::default() }];
        d.objs = vec![Obj { t: 900, what: "dragao".into(), ..Default::default() }, Obj { t: 1200, what: "dragao".into(), ..Default::default() }];
        d.marks = vec![Mark { t: 930, k: "torre".into(), us: true }];
        let r = rep("B", d);
        assert_eq!(of(&r, "sair").1, "Ainda estava no bot aos 14, 15, 16 e 17 minutos. Com a missão feita, o lugar do atirador é o mid.");
        assert_eq!(of(&r, "botmorte"), ("no".into(), "2 mortes no bot, aos 15:53 e 19:44.".into()));
        assert_eq!(of(&r, "forte").1, "Morreu sozinho aos 15:53 contra VARUS, com 1.250 de ouro a mais.");
        assert_eq!(of(&r, "cego").1, "Morreu para 2 ou mais no lado deles aos 19:44.");
        assert_eq!(of(&r, "dragao"), ("part".into(), "Você estava longe e seu time não levou nada em troca: dragão aos 20:00.".into()));
    }

    #[test]
    fn aula_do_suporte_e_do_mid() {
        let d = Deep { zones: zones(|_| "bot"), away: vec![6, 7], out: 1, early: 1, team_early: 5, alone: vec![530], me: Tot { cleared: 3, pinks: 2, ..Default::default() }, opp: Tot { cleared: 9, ..Default::default() }, ..Default::default() };
        let r = rep("S", d);
        assert_eq!(of(&r, "rodar"), ("ok".into(), "Esteve fora do bot aos 6 e 7 minutos e participou de 1 abate longe dele.".into()));
        assert!(of(&r, "sozinho").0 == "part" && of(&r, "comeco").0 == "no" && of(&r, "visao").0 == "no" && of(&r, "flash").0 == "na");
        let cs: Vec<i64> = (0..31).map(|i| if i <= 6 { i * 7 } else { i * 7 - 12 }).collect();
        let d = Deep { zones: zones(|_| "mid"), away: vec![7, 8], cs, ocs: (0..31).map(|i| i * 7).collect(), ..Default::default() };
        let mut r = rep("M", d);
        (r.cs10, r.csd10) = (60, -16);
        assert_eq!(of(&r, "empurra"), ("part".into(), "Aos 7 minutos a saída custou 8 ou mais de farm e nenhum abate veio dela.".into()));
        assert_eq!(of(&r, "farm"), ("no".into(), "60 de farm aos 10 minutos, 16 a menos que ele.".into()));
        assert!(lessons(&rep("T", Deep { zones: zones(|_| "top"), ..Default::default() }), &|s| s.into()).is_empty() && lessons(&Report::default(), &|s| s.into()).is_empty());
    }

    #[test]
    fn conta_por_regra() {
        let ok = rep("B", Deep { zones: zones(|i| if i < 13 { "bot" } else { "mid" }), ..Default::default() });
        let mut no = rep("B", Deep { zones: zones(|_| "bot"), ..Default::default() });
        no.win = false;
        let v: Vec<&Report> = (0..12).map(|i| if i % 2 == 0 { &ok } else { &no }).collect();
        let s = stats(&v, "B");
        let x = s.iter().find(|x| x.id == "sair").unwrap();
        assert!((x.ok, x.n) == (6, 12) && x.ok_wr == Some(1.0) && x.no_wr == Some(0.0));
        assert!(s.iter().all(|x| x.id != "onda") && s.iter().find(|x| x.id == "botmorte").unwrap().no_wr.is_none());
    }
}
