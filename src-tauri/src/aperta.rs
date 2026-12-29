//! Guarda som na memoria sem perder nada, ocupando bem menos: silencio nao ocupa, som baixo ocupa pouco.
//! Preve cada amostra pelas anteriores e guarda so o erro, com poucos bits (o mesmo principio do FLAC).
#![cfg_attr(not(windows), allow(dead_code))]
use std::collections::VecDeque;

/// Amostras (dos dois lados juntos) em cada bloco: 85 ms.
pub const BLOCO: usize = 8192;
/// Quantas usam o mesmo numero de bits.
const PARTE: usize = 256;

struct Bits {
    v: Vec<u8>,
    a: u64,
    n: u32,
}
impl Bits {
    fn poe(&mut self, x: u64, n: u32) {
        self.a = self.a << n | x;
        self.n += n;
        while self.n >= 8 {
            self.n -= 8;
            self.v.push((self.a >> self.n) as u8);
        }
    }
    fn fim(mut self) -> Box<[u8]> {
        if self.n > 0 {
            let f = 8 - self.n;
            self.poe(0, f);
        }
        self.v.into_boxed_slice()
    }
}

struct Le<'a> {
    v: &'a [u8],
    p: usize,
    a: u64,
    n: u32,
}
impl Le<'_> {
    fn enche(&mut self) {
        while self.n <= 48 {
            self.a = self.a << 8 | self.v.get(self.p).copied().unwrap_or(0) as u64;
            self.p += 1;
            self.n += 8;
        }
    }
    fn tira(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        self.enche();
        self.n -= n;
        (self.a >> self.n & ((1 << n) - 1)) as u32
    }
    /// Quantos zeros ate o proximo 1.
    fn zeros(&mut self) -> u32 {
        self.enche();
        let z = (self.a << (64 - self.n)).leading_zeros();
        self.n -= z + 1;
        z
    }
}

/// Acima disso o erro vai inteiro, para um barulho estranho nao virar uma fila de zeros.
const LONGO: u32 = 20;

/// Um lado: o erro da previsao de ordem 0, 1 ou 2, a que der menos.
fn lado(b: &mut Bits, s: &[i32], e: &mut Vec<u32>) {
    let zz = |x: i32| (x << 1 ^ x >> 31) as u32;
    let mut soma = [0u64; 3];
    let (mut a, mut c) = (0, 0);
    for x in s {
        soma[0] += x.unsigned_abs() as u64;
        soma[1] += (x - a).unsigned_abs() as u64;
        soma[2] += (x - 2 * a + c).unsigned_abs() as u64;
        (c, a) = (a, *x);
    }
    let o = (0..3).min_by_key(|i| soma[*i]).unwrap();
    e.clear();
    let (mut a, mut c) = (0, 0);
    for x in s {
        e.push(zz(match o { 0 => *x, 1 => x - a, _ => x - 2 * a + c }));
        (c, a) = (a, *x);
    }
    b.poe(o as u64, 2);
    for p in e.chunks(PARTE) {
        let m = p.iter().map(|x| *x as u64).sum::<u64>() / p.len() as u64;
        // k = 31 quer dizer: tudo zero
        if m == 0 && p.iter().all(|x| *x == 0) {
            b.poe(31, 5);
            continue;
        }
        let k = (64 - m.leading_zeros()).saturating_sub(1).min(20);
        b.poe(k as u64, 5);
        for x in p {
            let q = x >> k;
            if q < LONGO {
                b.poe(1, q + 1);
                b.poe((x & ((1 << k) - 1)) as u64, k);
            } else {
                b.poe(1, LONGO + 1);
                b.poe(*x as u64, 32);
            }
        }
    }
}

fn abre_lado(l: &mut Le, n: usize, s: &mut Vec<i32>) {
    s.clear();
    let o = l.tira(2);
    let (mut a, mut c) = (0i32, 0i32);
    let mut f = 0;
    while f < n {
        let m = PARTE.min(n - f);
        let k = l.tira(5);
        for _ in 0..m {
            let e = if k == 31 { 0 } else {
                let q = l.zeros();
                if q < LONGO { q << k | l.tira(k) } else { l.tira(32) }
            };
            let e = (e >> 1) as i32 ^ -((e & 1) as i32);
            let x = match o { 0 => e, 1 => e + a, _ => e + 2 * a - c };
            s.push(x);
            (c, a) = (a, x);
        }
        f += m;
    }
}

/// `None`: silencio total.
fn aperta(s: &[i16], t: &mut (Vec<i32>, Vec<u32>)) -> Option<Box<[u8]>> {
    if s.iter().all(|x| *x == 0) {
        return None;
    }
    let mut b = Bits { v: Vec::with_capacity(s.len()), a: 0, n: 0 };
    // o esquerdo, e a diferenca para o direito: quase sempre os dois sao parecidos
    t.0.clear();
    t.0.extend(s.chunks_exact(2).map(|p| p[0] as i32));
    lado(&mut b, &t.0, &mut t.1);
    t.0.clear();
    t.0.extend(s.chunks_exact(2).map(|p| p[1] as i32 - p[0] as i32));
    lado(&mut b, &t.0, &mut t.1);
    Some(b.fim())
}

fn abre(d: &[u8], n: usize, v: &mut Vec<i16>) {
    let mut l = Le { v: d, p: 0, a: 0, n: 0 };
    let (mut e, mut r) = (vec![], vec![]);
    abre_lado(&mut l, n / 2, &mut e);
    abre_lado(&mut l, n / 2, &mut r);
    v.clear();
    v.extend(e.iter().zip(&r).flat_map(|(a, b)| [*a as i16, (*a + *b) as i16]));
}

/// Uma fila de amostras. So as ultimas, que ainda nao fecharam um bloco, ficam abertas.
#[derive(Default)]
pub struct Fila {
    blocos: VecDeque<Option<Box<[u8]>>>,
    resto: Vec<i16>,
    /// Memoria de trabalho, para nao pedir outra a cada bloco.
    t: (Vec<i32>, Vec<u32>),
}
impl Fila {
    pub fn len(&self) -> usize {
        self.blocos.len() * BLOCO + self.resto.len()
    }
    pub fn is_empty(&self) -> bool {
        self.blocos.is_empty() && self.resto.is_empty()
    }
    pub fn clear(&mut self) {
        self.blocos.clear();
        self.resto.clear();
    }
    /// Quanto ocupa, em bytes.
    pub fn peso(&self) -> usize {
        self.blocos.iter().map(|b| b.as_ref().map_or(0, |x| x.len()) + 16).sum::<usize>() + self.resto.capacity() * 2
    }
    fn fecha(&mut self) {
        let b = aperta(&self.resto, &mut self.t);
        self.blocos.push_back(b);
        self.resto.clear();
    }
    pub fn poe(&mut self, mut s: &[i16]) {
        while !s.is_empty() {
            let n = (BLOCO - self.resto.len()).min(s.len());
            self.resto.extend_from_slice(&s[..n]);
            s = &s[n..];
            if self.resto.len() == BLOCO {
                self.fecha();
            }
        }
    }
    pub fn silencio(&mut self, mut n: usize) {
        while n > 0 {
            if self.resto.is_empty() && n >= BLOCO {
                self.blocos.push_back(None);
                n -= BLOCO;
                continue;
            }
            let m = (BLOCO - self.resto.len()).min(n);
            self.resto.resize(self.resto.len() + m, 0);
            n -= m;
            if self.resto.len() == BLOCO {
                self.fecha();
            }
        }
    }
    /// Joga fora o comeco, em blocos inteiros. Devolve quantas amostras sairam.
    pub fn corta(&mut self, max: usize) -> usize {
        let mut n = 0;
        while self.len() >= max + BLOCO && self.blocos.pop_front().is_some() {
            n += BLOCO;
        }
        n
    }
    /// Copia a partir da amostra `p` (pode ser antes do comeco) para `v`. Onde nao tem nada, nao mexe.
    pub fn copia(&self, p: i64, v: &mut [i16]) {
        let mut b = vec![];
        let fim = p + v.len() as i64;
        let mut poe = |ini: i64, s: &[i16]| {
            let (a, f) = (p.max(ini), fim.min(ini + s.len() as i64));
            if a < f {
                v[(a - p) as usize..(f - p) as usize].copy_from_slice(&s[(a - ini) as usize..(f - ini) as usize]);
            }
        };
        let i0 = (p.max(0) as usize / BLOCO).min(self.blocos.len());
        for (i, x) in self.blocos.iter().enumerate().skip(i0) {
            let ini = (i * BLOCO) as i64;
            if ini >= fim {
                return;
            }
            if let Some(d) = x {
                abre(d, BLOCO, &mut b);
                poe(ini, &b);
            }
        }
        poe((self.blocos.len() * BLOCO) as i64, &self.resto);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn volta(s: &[i16]) -> f32 {
        let mut f = Fila::default();
        for c in s.chunks(960) {
            f.poe(c);
        }
        let mut v = vec![0; s.len()];
        f.copia(0, &mut v);
        assert!(v == s, "voltou diferente");
        f.peso() as f32 / (s.len() * 2) as f32
    }
    #[test]
    fn volta_igual() {
        let n = BLOCO * 6 + 500;
        let tom = |v: f32| (0..n / 2).flat_map(|i| { let x = (i as f32 * 0.05).sin() * v; [x as i16, (x * 0.8 + (i as f32 * 0.31).sin() * v * 0.1) as i16] }).collect::<Vec<i16>>();
        assert!(volta(&vec![0; n]) < 0.4, "so o resto aberto ocupa");
        let (alto, baixo) = (volta(&tom(20_000.0)), volta(&tom(100.0)));
        assert!(alto < 0.95 && baixo < 0.55, "{alto} {baixo}");
        // o pior caso: chiado no maximo, e os extremos
        let mut r = fastrand::Rng::with_seed(7);
        let chiado: Vec<i16> = (0..n).map(|_| r.i16(..)).collect();
        assert!(volta(&chiado) < 1.35);
        let quina: Vec<i16> = (0..n).map(|i| if i / 3 % 2 == 0 { i16::MIN } else { i16::MAX }).collect();
        volta(&quina);
        // um estalo sozinho no meio do silencio
        let mut e = vec![0i16; n];
        (e[BLOCO + 77], e[BLOCO + 78], e[3 * BLOCO]) = (i16::MIN, i16::MAX, 1);
        volta(&e);
    }
    #[test]
    fn copia_um_pedaco() {
        let s: Vec<i16> = (0..BLOCO * 4 + 100).map(|i| (i * 7 % 3001) as i16 - 1500).collect();
        let mut f = Fila::default();
        f.poe(&s[..5000]);
        f.silencio(BLOCO * 2);
        f.poe(&s);
        let t = [&s[..5000], &vec![0; BLOCO * 2], &s[..]].concat();
        assert_eq!(f.len(), t.len());
        for (a, n) in [(0usize, 10usize), (4990, 30), (BLOCO - 3, BLOCO + 9), (BLOCO * 2, BLOCO * 4), (t.len() - 40, 40)] {
            let mut v = vec![9; n];
            f.copia(a as i64, &mut v);
            assert!(v == t[a..a + n] || t[a..a + n].iter().zip(&v).all(|(x, y)| x == y || *x == 0 && *y == 9), "{a} {n}");
        }
        // antes do comeco e depois do fim fica como estava
        let mut v = vec![0; 20];
        f.copia(-10, &mut v);
        assert!(v[..10].iter().all(|x| *x == 0) && v[10..] == s[..10]);
        f.copia(t.len() as i64 + 5, &mut v);
        let sai = f.corta(BLOCO * 3);
        assert!(sai % BLOCO == 0 && f.len() < BLOCO * 4 && f.len() >= BLOCO * 3);
        let mut v = vec![0; 500];
        f.copia((t.len() - sai - 500) as i64, &mut v);
        assert!(v == t[t.len() - 500..]);
    }
    /// cargo test --release velocidade -- --ignored --nocapture
    #[test]
    #[ignore]
    fn velocidade() {
        let mut r = fastrand::Rng::with_seed(3);
        for (n, v) in [("musica alta", 9000.0), ("jogo baixo", 90.0)] {
            let s: Vec<i16> = (0..96_000 * 60).map(|i| { let t = (i / 2) as f32; (((t * 0.021).sin() + (t * 0.13).sin() * 0.4 + (t * 0.71).sin() * 0.1 + r.f32() * 0.12) * v) as i16 }).collect();
            let t = std::time::Instant::now();
            let mut f = Fila::default();
            s.chunks(960).for_each(|c| f.poe(c));
            let a = t.elapsed();
            let mut o = vec![0; s.len()];
            let t = std::time::Instant::now();
            f.copia(0, &mut o);
            assert!(o == s);
            println!("{n}: {:.0}% do tamanho, aperta 1 min em {a:?}, abre em {:?}", f.peso() as f32 / s.len() as f32 * 50.0, t.elapsed());
        }
    }
}
