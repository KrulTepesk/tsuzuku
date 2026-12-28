//! Aviso de pausa: depois de perder, mostra como a pessoa costuma ir na partida seguinte.
//! So olha partidas que ja acabaram. Nao aparece durante o jogo e da para desligar.
use super::report::Report;
use serde::Serialize;

/// Duas partidas sao da mesma sentada se a outra comecou ate uma hora depois.
const PERTO: i64 = 3_600_000;
const POUCAS: usize = 5;

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Pausa {
    /// a partida que acabou de ser perdida
    pub id: String,
    pub title: String,
    pub text: String,
}

fn fim(r: &Report) -> i64 {
    r.when + r.dur * 1000
}

fn vezes(n: usize) -> &'static str {
    match n { 2 => "duas", 3 => "três", _ => "várias" }
}

/// `hora` diz a hora do dia (0 a 23) de um instante, no relogio do PC.
pub fn pausa<'a>(rs: impl Iterator<Item = &'a Report>, agora: i64, hora: impl Fn(i64) -> u32) -> Option<Pausa> {
    let mut l: Vec<&Report> = rs.collect();
    l.sort_by_key(|r| r.when);
    let u = *l.last()?;
    if u.win || agora - fim(u) > PERTO || agora < u.when {
        return None;
    }
    // derrotas seguidas na mesma sentada que terminam na partida i
    let seguidas = |i: usize| {
        let mut n = 0;
        while n <= i && !l[i - n].win && (n == 0 || l[i - n + 1].when - fim(l[i - n]) < PERTO) {
            n += 1;
        }
        n
    };
    let noite = |t: i64| hora(t) < 6;
    let n = seguidas(l.len() - 1);
    let conta = |f: &dyn Fn(usize) -> bool| {
        let v: Vec<bool> = (1..l.len()).filter(|i| f(*i)).map(|i| l[i].win).collect();
        (v.iter().filter(|w| **w).count(), v.len())
    };
    let (title, w, de, quando) = if n >= 2 {
        // compara com as vezes em que ele jogou logo depois de perder tantas ou mais
        let k = n.min(3);
        let c = |k: usize| conta(&|i| l[i].when - fim(l[i - 1]) < PERTO && seguidas(i - 1) >= k);
        let (k, (w, de)) = if k == 3 && c(3).1 >= POUCAS { (3, c(3)) } else { (2, c(2)) };
        (format!("{n} derrotas seguidas"), w, de, format!("Jogando logo depois de perder {} ou mais", vezes(k)))
    } else if noite(fim(u)) {
        let (w, de) = conta(&|i| noite(l[i].when));
        ("Derrota de madrugada".to_string(), w, de, "Jogando entre meia-noite e 6 horas".to_string())
    } else {
        return None;
    };
    let text = if de >= POUCAS {
        // jogando bem mesmo assim: nao ha por que avisar
        if w * 2 >= de {
            return None;
        }
        format!("{quando}, você venceu {w} de {de}. Que tal uma pausa antes da próxima?")
    } else {
        "Ainda há poucas partidas suas para medir se isso pesa. Uma pausa curta não custa nada.".into()
    };
    Some(Pausa { id: u.id.clone(), title, text })
}

pub fn hora_local(ms: i64) -> u32 {
    use chrono::{TimeZone, Timelike};
    chrono::Local.timestamp_millis_opt(ms).single().map_or(12, |t| t.hour())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// partidas de 30 min; o numero e o minuto em que comecou
    fn l(v: &[(i64, bool)]) -> Vec<Report> {
        v.iter().map(|(m, w)| Report { id: format!("p{m}"), when: m * 60_000, dur: 1800, win: *w, ..Default::default() }).collect()
    }
    fn p(v: &[(i64, bool)], min: i64, h: u32) -> Option<Pausa> {
        pausa(l(v).iter(), min * 60_000, |_| h)
    }

    #[test]
    fn avisa_so_quando_vale() {
        let (v, d) = (true, false);
        assert!(p(&[], 10, 15).is_none());
        assert!(p(&[(0, d)], 32, 15).is_none(), "uma derrota de dia nao avisa");
        assert!(p(&[(0, d), (40, v)], 72, 2).is_none(), "ganhou a ultima");
        assert!(p(&[(0, d), (200, d)], 232, 15).is_none(), "sao de sentadas diferentes");
        let x = p(&[(0, d), (40, d)], 72, 15).unwrap();
        assert!(x.id == "p40" && x.title == "2 derrotas seguidas" && x.text.contains("poucas partidas"), "{x:?}");
        assert!(p(&[(0, d), (40, d)], 200, 15).is_none(), "ja passou mais de uma hora");
        assert_eq!(p(&[(0, d)], 32, 2).unwrap().title, "Derrota de madrugada");
        // cinco sentadas: perde duas e joga a terceira. venceu 1 das 5
        let mut s: Vec<(i64, bool)> = (0..5).flat_map(|i| [(i * 1000, d), (i * 1000 + 40, d), (i * 1000 + 80, i == 0)]).collect();
        s.extend([(9000, d), (9040, d)]);
        assert_eq!(p(&s, 9072, 15).unwrap().text, "Jogando logo depois de perder duas ou mais, você venceu 1 de 5. Que tal uma pausa antes da próxima?");
        // quem costuma reagir bem nao recebe aviso
        for x in s.iter_mut().filter(|x| x.0 % 1000 == 80) {
            x.1 = true;
        }
        assert!(p(&s, 9072, 15).is_none());
    }
}
