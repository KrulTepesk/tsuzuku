//! Qual pagina de runas mostrar. Paginas exatas quase nunca se repetem, entao primeiro compara a
//! runa principal com a segunda arvore, e so depois escolhe os detalhes dentro da melhor.

use crate::lp::agg::{Count, WL};
use serde::Serialize;
use std::collections::BTreeMap;

const K: f64 = 400.0; // quanto uma combinacao precisa jogar para se afastar da media do campeao
const CLEAR: f64 = 0.67; // 3 chances em 4 de ser mesmo melhor

#[derive(Serialize, Default, Clone, Debug)]
pub struct Group {
    pub key: String, // a pagina completa que representa a combinacao
    pub n: i64,
    pub w: i64,
    pub pro: i64, // pros com a mesma combinacao
}
#[derive(Serialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Pick {
    pub groups: Vec<Group>, // a escolhida vem primeiro
    pub by: &'static str,   // vence, usada, pros
    pub pro_n: i64,
    pub pro_key: String, // o que os pros mais usam
}

/// kind e a runa principal e a segunda arvore de uma pagina.
fn kind(p: &str) -> Option<(i64, i64)> {
    let v: Vec<i64> = p.split(',').filter_map(|x| x.parse().ok()).collect();
    (v.len() == 11).then(|| (v[1], v[5]))
}
type By<'a> = BTreeMap<(i64, i64), Vec<(&'a String, WL)>>;
fn split(c: &Count<String>) -> By<'_> {
    let mut o = By::new();
    for (p, w) in c {
        if let Some(k) = kind(p) {
            o.entry(k).or_default().push((p, *w));
        }
    }
    o
}
fn total(v: &[(&String, WL)]) -> WL {
    let mut t = WL::default();
    v.iter().for_each(|x| t.sum(x.1));
    t
}

/// detail escolhe os detalhes: cada runa vale o que ela rendeu em todas as paginas da combinacao.
fn detail(v: &[(&String, WL)]) -> String {
    let t = total(v);
    let r0 = (t.w as f64 + 50.0) / (t.n as f64 + 100.0);
    let mut by: BTreeMap<&str, WL> = BTreeMap::new();
    for (p, w) in v {
        p.split(',').for_each(|r| by.entry(r).or_default().sum(*w));
    }
    let max = v.iter().map(|x| x.1.n).max().unwrap_or(0);
    let score = |p: &str| p.split(',').filter_map(|r| by.get(r)).map(|w| (w.w as f64 + r0 * K) / (w.n as f64 + K)).sum::<f64>();
    // so entre paginas que alguem usa de verdade; no empate, a mais usada
    v.iter().filter(|x| x.1.n * 5 >= max).max_by(|a, b| (score(a.0) + 1e-4 * a.1.n as f64 / max as f64).total_cmp(&(score(b.0) + 1e-4 * b.1.n as f64 / max as f64)).then_with(|| b.0.cmp(a.0))).map(|x| x.0.clone()).unwrap_or_default()
}
fn most(v: &[(&String, WL)]) -> String {
    v.iter().max_by(|a, b| a.1.n.cmp(&b.1.n).then_with(|| b.0.cmp(a.0))).map(|x| x.0.clone()).unwrap_or_default()
}

pub fn pick(all: &Count<String>, pros: &Count<String>) -> Pick {
    let (g, pg) = (split(all), split(pros));
    let mut o = Pick { by: "usada", pro_n: pg.values().map(|v| total(v).n).sum(), ..Default::default() };
    let fav = pg.iter().max_by_key(|(_, v)| total(v).n).map(|(k, v)| (*k, total(v).n));
    // preferencia de verdade: pelo menos 5 partidas e metade delas
    let fav = fav.filter(|(_, n)| o.pro_n >= 5 && n * 2 >= o.pro_n).map(|x| x.0);
    o.pro_key = fav.map(|k| most(&pg[&k])).unwrap_or_default();
    let n: i64 = g.values().map(|v| total(v).n).sum();
    let w: i64 = g.values().map(|v| total(v).w).sum();
    let mut l: Vec<((i64, i64), WL)> = g.iter().map(|(k, v)| (*k, total(v))).collect();
    l.sort_by(|a, b| b.1.n.cmp(&a.1.n).then(a.0.cmp(&b.0)));
    let mut top = l.first().map(|x| x.0);
    let few = n < 60;
    if few {
        if let Some(f) = fav {
            (top, o.by) = (Some(f), "pros");
        }
    } else {
        let r0 = w as f64 / n as f64;
        let post = |x: WL| ((x.w as f64 + r0 * K) / (x.n as f64 + K), 0.25 / (x.n as f64 + K));
        let ok: Vec<_> = l.iter().filter(|x| x.1.n >= 20.max(n * 8 / 100)).collect();
        if let Some(best) = ok.iter().max_by(|a, b| post(a.1).0.total_cmp(&post(b.1).0)) {
            let b = post(best.1);
            let tie: Vec<_> = ok.iter().filter(|x| {
                let p = post(x.1);
                x.0 == best.0 || (b.0 - p.0) / (b.1 + p.1).sqrt() < CLEAR
            }).map(|x| x.0).collect();
            // `ok` esta por uso, entao o primeiro do empate e o mais usado
            (top, o.by) = match fav.filter(|f| tie.len() > 1 && tie.contains(f)) {
                Some(f) => (Some(f), "pros"),
                None if tie.len() == 1 && ok.len() > 1 => (tie.first().copied(), "vence"),
                None => (tie.first().copied(), "usada"),
            };
        }
    }
    let Some(top) = top else { return o };
    let mk = |k: &(i64, i64), byp: bool| {
        let t = g.get(k).map(|v| total(v)).unwrap_or_default();
        let key = match (byp, pg.get(k), g.get(k)) {
            (true, Some(p), _) => most(p),
            (_, _, Some(v)) => detail(v),
            (_, Some(p), None) => most(p),
            _ => String::new(),
        };
        Group { key, n: t.n, w: t.w, pro: pg.get(k).map_or(0, |v| total(v).n) }
    };
    o.groups.push(mk(&top, o.by == "pros"));
    o.groups.extend(l.iter().filter(|x| x.0 != top).take(3).map(|x| mk(&x.0, false)));
    // a dos pros aparece na lista mesmo quando nao e a escolhida
    if let Some(f) = fav.filter(|f| *f != top && !l.iter().filter(|x| x.0 != top).take(3).any(|x| x.0 == *f)) {
        o.groups.push(mk(&f, false));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pg(k: i64, s: i64, x: i64) -> String {
        format!("8200,{k},8226,{x},8236,{s},8345,8347,5007,5008,5011")
    }
    fn c(v: &[(String, i64, i64)]) -> Count<String> {
        v.iter().map(|(k, n, w)| (k.clone(), WL::new(*n, *w))).collect()
    }
    #[test]
    fn serafine_de_verdade() {
        // os numeros do elo em 27/12: a dos pros fica atras, entao o elo decide
        let e = c(&[(pg(8214, 8400, 8210), 742, 403), (pg(8229, 8300, 8210), 194, 105), (pg(8214, 8300, 8210), 166, 79)]);
        let p = c(&[(pg(8214, 8300, 8210), 9, 5), (pg(8214, 8400, 8210), 1, 0)]);
        let r = pick(&e, &p);
        assert_eq!((r.by, kind(&r.groups[0].key)), ("usada", Some((8214, 8400))));
        assert!(r.groups.iter().any(|g| g.pro == 9) && r.pro_n == 10);
    }
    #[test]
    fn quem_decide() {
        let e = c(&[(pg(1, 8400, 8210), 500, 255), (pg(2, 8400, 8210), 450, 230)]);
        let p = c(&[(pg(2, 8400, 8234), 8, 4)]);
        assert_eq!((pick(&e, &p).by, pick(&e, &c(&[])).by), ("pros", "usada"));
        // empate: vale a dos pros, com os detalhes deles
        assert!(pick(&e, &p).groups[0].key.contains("8234"));
        let e = c(&[(pg(1, 8400, 8210), 900, 430), (pg(2, 8400, 8210), 700, 410)]);
        let r = pick(&e, &c(&[(pg(1, 8400, 8210), 9, 9)]));
        assert_eq!((r.by, kind(&r.groups[0].key).unwrap().0), ("vence", 2));
        // poucos jogos no elo
        assert_eq!(pick(&c(&[(pg(1, 8400, 8210), 12, 9)]), &p).by, "pros");
        assert!(pick(&c(&[]), &c(&[])).groups.is_empty());
        assert_eq!(pick(&c(&[("quebrada".into(), 9, 9)]), &p).groups.len(), 1);
    }
    #[test]
    fn detalhes_nao_seguem_a_sorte() {
        // 3 vitorias em 3 nao vencem uma pagina de 300 jogos
        let e = c(&[(pg(1, 8400, 8210), 300, 160), (pg(1, 8400, 8234), 3, 3)]);
        assert!(pick(&e, &c(&[])).groups[0].key.contains("8210"));
    }
}
