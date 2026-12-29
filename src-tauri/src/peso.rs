//! Quanto cada parte do Tsuzuku gasta com o jogo aberto, e o que ele estava fazendo na hora de um pico.
//! Vai para o mesmo relatorio da gravacao, para dar para comparar com o que aconteceu na partida.
use std::collections::BTreeMap;
use std::sync::Mutex;

static FAZENDO: Mutex<BTreeMap<&'static str, u32>> = Mutex::new(BTreeMap::new());
/// Comecou e terminou entre duas medidas: ainda assim entra na linha.
static RECENTE: Mutex<Vec<&'static str>> = Mutex::new(vec![]);

/// Enquanto existir, o app esta fazendo isto.
pub struct Tarefa(&'static str);
pub fn faz(n: &'static str) -> Tarefa {
    *FAZENDO.lock().unwrap().entry(n).or_default() += 1;
    Tarefa(n)
}
impl Drop for Tarefa {
    fn drop(&mut self) {
        let mut f = FAZENDO.lock().unwrap();
        if let Some(n) = f.get_mut(self.0) {
            *n -= 1;
            if *n == 0 {
                f.remove(self.0);
            }
        }
        drop(f);
        let mut r = RECENTE.lock().unwrap();
        if r.len() < 20 && !r.contains(&self.0) {
            r.push(self.0);
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn agora() -> String {
    let mut l: Vec<&str> = FAZENDO.lock().unwrap().keys().copied().collect();
    for x in std::mem::take(&mut *RECENTE.lock().unwrap()) {
        if !l.contains(&x) {
            l.push(x);
        }
    }
    if l.is_empty() { "nada em especial".into() } else { l.join(", ") }
}

#[cfg_attr(not(windows), allow(dead_code))]
/// O uso de cada parte, em % de um nucleo.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Uso {
    pub app: f32,
    pub janela: f32,
    pub gravador: f32,
}
#[cfg_attr(not(windows), allow(dead_code))]
impl Uso {
    /// Passou do normal? O gravador trabalha sempre, entao o limite dele e maior.
    pub fn alto(&self) -> bool {
        self.app >= 30.0 || self.janela >= 30.0 || self.gravador >= 45.0
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
/// Um minuto de medidas.
#[derive(Default)]
pub struct Minuto {
    n: u32,
    soma: Uso,
    max: Uso,
}
#[cfg_attr(not(windows), allow(dead_code))]
impl Minuto {
    pub fn poe(&mut self, u: Uso) {
        self.n += 1;
        for (s, m, x) in [(&mut self.soma.app, &mut self.max.app, u.app), (&mut self.soma.janela, &mut self.max.janela, u.janela), (&mut self.soma.gravador, &mut self.max.gravador, u.gravador)] {
            *s += x;
            *m = m.max(x);
        }
    }
    pub fn linha(&self, mb: [u64; 3]) -> String {
        let n = self.n.max(1) as f32;
        let p = |q: &str, s: f32, m: f32, b: u64| format!("{q} {:.1}% (máximo {m:.0}%), {b} MB", s / n);
        format!("peso em 1 min: {} · {} · {}", p("app", self.soma.app, self.max.app, mb[0]), p("janela", self.soma.janela, self.max.janela, mb[1]), p("gravador", self.soma.gravador, self.max.gravador, mb[2]))
    }
}

#[cfg(windows)]
pub fn vigia(dir: std::path::PathBuf) {
    use crate::{grava, local, sys};
    use std::io::Write;
    use std::sync::atomic::Ordering::SeqCst;
    use std::time::{Duration, Instant};
    let anota = |t: String| {
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(dir.join("gravacao.txt")) {
            let _ = f.write_all(format!("{} {t}\n", grava::hora()).as_bytes());
        }
    };
    let eu = std::process::id();
    loop {
        std::thread::sleep(Duration::from_secs(3));
        if !local::EM_JOGO.load(SeqCst) {
            continue;
        }
        // partida aberta: uma medida por segundo
        let (mut parte, mut antes): (Vec<(u32, u8)>, BTreeMap<u32, i64>) = Default::default();
        let (mut volta, mut min, mut gpu_em) = (0u32, Minuto::default(), None::<Instant>);
        let mut t = Instant::now();
        while local::EM_JOGO.load(SeqCst) {
            if volta % 10 == 0 {
                parte = sys::minhas_partes(eu);
            }
            let dt = t.elapsed().as_secs_f32();
            t = Instant::now();
            let mut u = Uso::default();
            for (pid, q) in &parte {
                let Some(c) = sys::tempo_de(*pid) else { continue };
                let d = antes.insert(*pid, c).map_or(0, |a| c - a) as f32 / 100_000.0 / dt.max(0.1);
                *match q { 0 => &mut u.app, 1 => &mut u.janela, _ => &mut u.gravador } += d;
            }
            volta += 1;
            if volta > 1 {
                min.poe(u);
            }
            let fazia = agora();
            if u.alto() && volta > 1 {
                // a placa so e medida quando algo passou do normal, porque medir tambem custa
                let g = if (u.app >= 30.0 || u.janela >= 30.0) && gpu_em.is_none_or(|x| x.elapsed() > Duration::from_secs(120)) {
                    gpu_em = Some(Instant::now());
                    sys::placa_de(&parte.iter().map(|x| x.0).collect::<Vec<_>>()).map(|(nos, todos)| format!(" · placa {nos:.0}% de {todos:.0}%")).unwrap_or_default()
                } else {
                    String::new()
                };
                anota(format!("PICO: app {:.0}% · janela {:.0}% · gravador {:.0}%{g} · fazendo: {fazia}", u.app, u.janela, u.gravador));
            }
            if volta % 60 == 0 {
                let mb = [0u8, 1, 2].map(|q| parte.iter().filter(|x| x.1 == q).filter_map(|x| sys::memoria_de(x.0)).sum::<u64>() / 1_000_000);
                anota(std::mem::take(&mut min).linha(mb));
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conta_o_que_fazia() {
        {
            let _a = faz("teste a");
            let _b = faz("teste b");
            let _c = faz("teste a");
            drop(_c);
            let x = agora();
            assert!(x.contains("teste a") && x.contains("teste b"), "{x}");
        }
        // terminou, mas foi desde a ultima medida: aparece uma vez
        assert!(agora().contains("teste b"));
        assert!(!agora().contains("teste b"));
        let mut m = Minuto::default();
        m.poe(Uso { app: 2.0, janela: 0.0, gravador: 4.0 });
        m.poe(Uso { app: 4.0, janela: 50.0, gravador: 6.0 });
        assert_eq!(m.linha([80, 210, 190]), "peso em 1 min: app 3.0% (máximo 4%), 80 MB · janela 25.0% (máximo 50%), 210 MB · gravador 5.0% (máximo 6%), 190 MB");
        assert!(Uso { janela: 31.0, ..Default::default() }.alto() && !Uso { gravador: 40.0, ..Default::default() }.alto());
    }
}
