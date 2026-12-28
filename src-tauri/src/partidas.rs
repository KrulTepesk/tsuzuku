//! Liga os videos as partidas do LoL: os clipes de qualquer programa e as mortes que o app grava.
use crate::{corte, db, local, lp, player, sys, App, R};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// A pasta das mortes. Fica fora da aba Clipes.
pub const PASTA: &str = "Mortes no LoL";

/// O que interessa de uma partida lida da Riot.
#[derive(Clone, Debug, Default)]
pub struct Jogo {
    pub id: String,
    pub champ: String,
    pub criada: i64, // em segundos; o carregamento vem depois
    pub ini: i64,    // quando o relogio da partida comecou; 0 = ainda nao se sabe
    pub dur: i64,
    pub marcas: Vec<(i64, String, bool)>,
}

/// O que o jogo dizia na hora em que o video foi salvo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hora {
    pub t: f64, // segundo da partida no fim do video
    pub champ: String,
    pub ini: i64,
}

pub fn da_morte(p: &Path) -> bool {
    p.components().any(|c| c.as_os_str() == PASTA)
}

pub fn relogio(t: i64) -> String {
    let t = t.max(0);
    format!("{}:{:02}", t / 60, t % 60)
}

/// A partida de um video, pelo comeco dela (`ini`) ou, sem isso, pela hora em que o arquivo nasceu.
fn acha(js: &[Jogo], ini: Option<i64>, ts: i64) -> Option<&Jogo> {
    js.iter().find(|j| match (ini, j.ini) {
        (Some(i), 0) => (j.criada - 60..j.criada + 900).contains(&i),
        (Some(i), c) => (i - c).abs() < 150,
        (None, 0) => (j.criada + 30..j.criada + j.dur + 420).contains(&ts),
        (None, c) => (c..c + j.dur + 90).contains(&ts),
    })
}

/// O que voce fez entre dois momentos da partida, e quando comecou.
fn fato(m: &[(i64, String, bool)], a: i64, b: i64) -> Option<(String, i64)> {
    let em = |k: &str| m.iter().filter(|x| x.1 == k && x.0 >= a && x.0 <= b).map(|x| x.0).collect::<Vec<i64>>();
    let (ab, aj, mo) = (em("abate"), em("assist"), em("morte"));
    // a maior sequencia, com ate 10 s entre um abate e outro
    let (mut seq, mut melhor): (Vec<i64>, Vec<i64>) = (vec![], vec![]);
    for t in &ab {
        if seq.last().is_some_and(|u| t - u > 10) {
            seq.clear();
        }
        seq.push(*t);
        if seq.len() > melhor.len() {
            melhor = seq.clone();
        }
    }
    let n = |l: &[i64], um: &str, varios: &str| if l.len() == 1 { um.to_string() } else { format!("{} {varios}", l.len()) };
    let eu = match melhor.len() {
        0 if aj.is_empty() => None,
        0 => Some((n(&aj, "Assistência", "assistências"), aj[0])),
        1 => Some((n(&ab, "Abate", "abates"), ab[0])),
        q => Some((["Double kill", "Triple kill", "Quadra kill", "Penta kill"][(q - 2).min(3)].into(), melhor[0])),
    };
    let ob = [("barao", "Barão"), ("anciao", "Dragão Ancião"), ("dragao", "Dragão"), ("arauto", "Arauto")]
        .iter()
        .find_map(|(k, nome)| m.iter().find(|x| x.1 == *k && x.2 && x.0 >= a && x.0 <= b).map(|x| (*nome, x.0)));
    match (eu, ob) {
        (Some((e, t)), Some((o, u))) => Some((format!("{e} e {}", o.to_lowercase()), t.min(u))),
        (Some(x), None) => Some(x),
        (None, Some((o, t))) => Some((o.into(), t)),
        (None, None) => mo.first().map(|t| ("Morte".into(), *t)),
    }
}

/// Poe em cada clipe do LoL a partida, o momento e um nome, quando a pessoa nao deu um.
pub fn liga(l: &mut [Value], js: &[Jogo]) {
    for x in l.iter_mut().filter(|x| local::chave(x["jogo"].as_str().unwrap_or("")) == "leagueoflegends") {
        let meu = x["fonte"] == "tsuzuku";
        // corte ou montagem: nasceu depois, em outra hora
        if meu && x["tipo"].is_null() {
            continue;
        }
        let (ts, ini, t) = (x["ts"].as_i64().unwrap_or(0), x["ini"].as_i64(), x["t"].as_f64());
        let j = acha(js, ini, ts);
        let sabe = j.filter(|j| j.ini > 0);
        let fim = t.map(|t| t as i64).or(sabe.map(|j| ts - j.ini));
        if let Some(j) = j {
            x["partida"] = json!(j.id);
        }
        let Some(fim) = fim else { continue };
        let champ = x["champ"].as_str().map(String::from).or(j.map(|j| j.champ.clone())).unwrap_or_default();
        let dur = x["seg"].as_f64().map(|s| s as i64 + 1).unwrap_or(34);
        let de_app = x["tipo"] == "auto";
        // o clipe automatico antigo so sabe quando foi salvo, uns 15 s depois da jogada
        let (a, b) = if de_app && t.is_none() { (fim - 55, fim - 5) } else { (fim - dur, fim) };
        let f = j.and_then(|j| fato(&j.marcas, a, b));
        let quando = f.as_ref().map(|f| f.1).unwrap_or(if de_app { b - 10 } else { a }).max(0);
        x["jt"] = json!(quando);
        x["de"] = json!(a.max(0));
        x["ate"] = json!(fim.max(0));
        let nome = x["titulo"].as_str().unwrap_or("");
        if nome.is_empty() {
            let q = f.map(|f| f.0).unwrap_or("Clipe".into());
            x["titulo"] = json!(if champ.is_empty() { format!("{q} aos {}", relogio(quando)) } else { format!("{q} de {champ} aos {}", relogio(quando)) });
        } else if de_app && !champ.is_empty() && nome.ends_with(&format!(" de {champ}")) {
            x["titulo"] = json!(format!("{nome} aos {}", relogio(quando)));
        }
    }
}

/// Os videos de mortes que ainda estao no PC, com a partida de cada um.
pub fn mortes(c: &Connection, js: &[Jogo]) -> Vec<Value> {
    let mut l = db::rows(c, "SELECT path, champ, t, ini, guarda FROM mortes ORDER BY ini DESC, t", &[]).unwrap_or_default();
    l.retain(|x| x["path"].as_str().is_some_and(|p| Path::new(p).is_file()));
    for x in &mut l {
        let j = acha(js, x["ini"].as_i64(), 0);
        x["partida"] = json!(j.map(|j| &j.id));
        x["guarda"] = json!(x["guarda"] == 1);
        x["tam"] = json!(x["path"].as_str().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()));
    }
    l
}

/// Quais mortes ja podem ir para a Lixeira: tudo que passa das `n` partidas mais novas, menos o que foi guardado.
fn velhas(c: &Connection, n: usize) -> Vec<String> {
    let l = db::rows(c, "SELECT path, ini, guarda FROM mortes ORDER BY ini DESC", &[]).unwrap_or_default();
    let (mut partidas, mut ult, mut out) = (0, i64::MAX, vec![]);
    for x in &l {
        let i = x["ini"].as_i64().unwrap_or(0);
        // o comeco e calculado a cada morte e pode variar um segundo ou outro
        if ult - i > 180 {
            partidas += 1;
        }
        ult = i;
        if partidas > n && x["guarda"] != 1 {
            out.extend(x["path"].as_str().map(String::from));
        }
    }
    out
}

pub fn quantas(c: &Connection) -> usize {
    db::setting(c, "g_mortes_n").and_then(|x| x.parse().ok()).filter(|n| (1..=100).contains(n)).unwrap_or(10)
}

/// Manda para a Lixeira as mortes das partidas antigas. So mexe em arquivos que o app criou na pasta das mortes.
pub fn limpa(a: &App) -> usize {
    let l: Vec<String> = {
        let c = a.db.lock().unwrap();
        velhas(&c, quantas(&c)).into_iter().filter(|p| da_morte(Path::new(p))).collect()
    };
    apaga(a, &l)
}

/// Devolve quantas sairam. O registro so some junto com o arquivo.
fn apaga(a: &App, l: &[String]) -> usize {
    let ha: Vec<String> = l.iter().filter(|p| Path::new(p).is_file()).cloned().collect();
    if !ha.is_empty() {
        let _ = sys::lixeira(&ha);
    }
    let c = a.db.lock().unwrap();
    // disco desligado nao e arquivo apagado: a pasta precisa existir
    let foi = |p: &String| !Path::new(p).exists() && Path::new(p).parent().is_some_and(|d| d.is_dir());
    l.iter().filter(|p| foi(p)).filter(|p| c.execute("DELETE FROM mortes WHERE path=?1", [p]).is_ok_and(|n| n > 0)).count()
}

/// As mortes de partidas que nunca vao aparecer na lista, como as de ARAM, que a 0.15.0 gravava.
/// `js` tem as partidas de todas as contas. Tambem diz se ja da para encerrar: o que veio depois
/// da ultima partida lida pode so nao ter chegado ainda.
fn orfas(c: &Connection, js: &[Jogo]) -> (Vec<String>, bool) {
    let nova = js.iter().map(|j| j.criada).max().unwrap_or(0);
    let l = db::rows(c, "SELECT path, ini, guarda FROM mortes", &[]).unwrap_or_default();
    let sem: Vec<_> = l.iter().filter(|x| acha(js, x["ini"].as_i64(), 0).is_none() && x["guarda"] != 1).collect();
    let (velhas, novas): (Vec<_>, Vec<_>) = sem.into_iter().partition(|x| x["ini"].as_i64().unwrap_or(0) < nova);
    (velhas.iter().filter_map(|x| x["path"].as_str().map(String::from)).collect(), novas.is_empty())
}

/// Fora de jogo, poe a pasta das mortes em ordem: tira as antigas, tira as de ARAM e diminui o resto.
pub fn cuida(app: &AppHandle, a: &App, limpar: bool) {
    if limpar {
        limpa(a);
    }
    let feito = |k: &str| db::setting(&a.db.lock().unwrap(), k).as_deref() == Some("1");
    if !feito("mortes_orfas") {
        let js = app.state::<Arc<lp::Lol>>().pega().and_then(|x| x.jogos_todos());
        if let Some(js) = js.filter(|j| !j.is_empty()) {
            let (l, fim) = orfas(&a.db.lock().unwrap(), &js);
            let l: Vec<String> = l.into_iter().filter(|p| da_morte(Path::new(p))).collect();
            let n = apaga(a, &l);
            if fim && n == l.len() {
                let _ = db::set_setting(&a.db.lock().unwrap(), "mortes_orfas", "1");
            }
        }
    }
    let jogando = || local::EM_JOGO.load(SeqCst) || local::JOGANDO.load(SeqCst);
    let para = AtomicBool::new(false);
    loop {
        // as mais novas primeiro: sao as que a pessoa vai abrir
        let l = db::rows(&a.db.lock().unwrap(), "SELECT path FROM mortes WHERE menor=0 ORDER BY ini DESC, t", &[]).unwrap_or_default();
        let aberto = player::tocando(app);
        let Some(p) = l.iter().filter_map(|x| x["path"].as_str()).find(|p| aberto.as_deref() != Some(*p) && Path::new(p).is_file()) else { return };
        if jogando() || corte::ocupado(app) {
            return;
        }
        let r = corte::encolhe(a, p, &para, &|| if jogando() { para.store(true, SeqCst) });
        if para.load(SeqCst) || r.is_err() && player::mpv(a).is_none() {
            return; // a partida comecou no meio, ou o player ainda nao foi baixado
        }
        // 1 = pronto, 2 = nao deu: fica como esta
        let _ = a.db.lock().unwrap().execute("UPDATE mortes SET menor=?2 WHERE path=?1", params![p, if r.is_ok() { 1 } else { 2 }]);
    }
}

pub fn guarda(c: &Connection, paths: &[String], sim: bool) -> R<()> {
    for p in paths {
        c.execute("UPDATE mortes SET guarda=?2 WHERE path=?1", params![p, sim as i64]).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A pessoa pediu para apagar estas.
pub fn tira(a: &App, paths: &[String], aberto: Option<String>) -> R<usize> {
    let l: Vec<String> = {
        let c = a.db.lock().unwrap();
        paths.iter().filter(|p| aberto.as_ref() != Some(p) && c.query_row("SELECT 1 FROM mortes WHERE path=?1", [p], |_| Ok(())).is_ok()).cloned().collect()
    };
    match apaga(a, &l) {
        0 => Err("O Windows não mandou nenhum vídeo para a Lixeira.".into()),
        n => Ok(n),
    }
}

pub fn anota(c: &Connection, p: &Path, h: &Hora) -> R<()> {
    // t e o segundo da morte, 3 antes do fim do video
    c.execute("INSERT OR REPLACE INTO mortes(path,champ,t,ini) VALUES(?1,?2,?3,?4)", params![p.display().to_string(), h.champ, h.t, h.ini]).map(|_| ()).map_err(|e| e.to_string())
}

pub fn pasta(clipes: PathBuf) -> PathBuf {
    clipes.join(PASTA)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn jogo() -> Jogo {
        let m = |t: i64, k: &str, us: bool| (t, k.to_string(), us);
        Jogo { id: "BR1_1".into(), champ: "Jhin".into(), criada: 1000, ini: 1090, dur: 1500, marcas: vec![m(325, "abate", true), m(332, "abate", true), m(500, "morte", false), m(700, "assist", true), m(705, "barao", true), m(900, "dragao", false)] }
    }
    fn clipe(ts: i64, tipo: Option<&str>, titulo: Option<&str>) -> Value {
        json!({"jogo": "League of Legends", "fonte": "tsuzuku", "ts": ts, "tipo": tipo, "titulo": titulo})
    }
    fn nome(x: Value, js: &[Jogo]) -> Value {
        let mut l = vec![x];
        liga(&mut l, js);
        l.pop().unwrap()
    }

    #[test]
    fn nomes_de_clipes_antigos() {
        let js = [jogo()];
        // o atalho, 10 s depois da jogada
        let x = nome(clipe(1090 + 342, Some("manual"), None), &js);
        assert_eq!((x["titulo"].as_str(), x["partida"].as_str(), x["jt"].as_i64()), (Some("Double kill de Jhin aos 5:25"), Some("BR1_1"), Some(325)));
        // o automatico ja tinha nome e ganha so o minuto
        assert_eq!(nome(clipe(1090 + 347, Some("auto"), Some("Double kill de Jhin")), &js)["titulo"], "Double kill de Jhin aos 5:25");
        // nome da pessoa nao muda, mas o clipe entra na partida
        let x = nome(clipe(1090 + 342, Some("manual"), Some("olha isso")), &js);
        assert!(x["titulo"] == "olha isso" && x["partida"] == "BR1_1");
        assert_eq!(nome(clipe(1090 + 520, Some("manual"), None), &js)["titulo"], "Morte de Jhin aos 8:20");
        assert_eq!(nome(clipe(1090 + 710, Some("manual"), None), &js)["titulo"], "Assistência e barão de Jhin aos 11:40");
        assert_eq!(nome(clipe(1090 + 905, Some("manual"), None), &js)["titulo"], "Clipe de Jhin aos 14:31", "dragao deles nao e jogada sua");
        // corte, outro jogo e clipe de outra hora ficam de fora
        assert!(nome(clipe(1500, None, Some("corte")), &js)["partida"].is_null() && nome(clipe(9000, Some("manual"), None), &js)["partida"].is_null());
        let mut x = clipe(1500, Some("manual"), None);
        x["jogo"] = json!("Dota 2");
        assert!(nome(x, &js)["partida"].is_null());
        // NVIDIA e Discord entram pela hora
        let mut x = clipe(1090 + 342, None, None);
        x["fonte"] = json!("nvidia");
        assert_eq!(nome(x, &js)["titulo"], "Double kill de Jhin aos 5:25");
    }

    #[test]
    fn nomes_de_clipes_novos() {
        // o jogo disse o minuto e o campeao: da nome antes de a Riot publicar a partida
        let mut x = clipe(5000, Some("manual"), None);
        (x["ini"], x["t"], x["seg"], x["champ"]) = (json!(1092), json!(340.0), json!(30.0), json!("Jhin"));
        assert_eq!(nome(x.clone(), &[])["titulo"], "Clipe de Jhin aos 5:09");
        assert_eq!(nome(x, &[jogo()])["titulo"], "Double kill de Jhin aos 5:25");
        let mut x = clipe(5000, Some("auto"), Some("Double kill de Jhin aos 5:25"));
        (x["ini"], x["t"], x["seg"], x["champ"]) = (json!(1092), json!(337.0), json!(27.0), json!("Jhin"));
        assert_eq!(nome(x, &[jogo()])["titulo"], "Double kill de Jhin aos 5:25");
        // sem o comeco exato, liga pela hora de criacao mas nao inventa o minuto
        let x = nome(clipe(1500, Some("manual"), None), &[Jogo { ini: 0, ..jogo() }]);
        assert!(x["partida"] == "BR1_1" && x["titulo"].is_null());
    }

    #[test]
    fn limpeza_das_mortes() {
        let c = Connection::open_in_memory().unwrap();
        db::tabela_mortes(&c).unwrap();
        for p in 0..12i64 {
            for m in 0..3i64 {
                // cada morte calcula o comeco com um segundo de diferenca
                anota(&c, Path::new(&format!("/v/{PASTA}/{p}-{m}.mp4")), &Hora { t: 100.0 * m as f64, champ: "Jhin".into(), ini: 10_000 + p * 2400 + m }).unwrap();
            }
        }
        let mut v = velhas(&c, 10);
        v.sort();
        assert_eq!(v, ["0-0", "0-1", "0-2", "1-0", "1-1", "1-2"].map(|x| format!("/v/{PASTA}/{x}.mp4")));
        guarda(&c, &[format!("/v/{PASTA}/0-1.mp4")], true).unwrap();
        assert!(velhas(&c, 10).len() == 5 && velhas(&c, 12).is_empty() && quantas(&c) == 10);
        // ARAM: nao esta em nenhuma partida. so sai o que e mais velho que a ultima partida lida
        let j = |i: i64| Jogo { criada: 10_000 + i * 2400 - 80, ini: if i % 2 == 0 { 10_000 + i * 2400 } else { 0 }, dur: 1500, ..Default::default() };
        let js: Vec<Jogo> = (1..11).filter(|i| *i != 5).map(j).collect();
        let (v, fim) = orfas(&c, &js);
        assert!(v.len() == 5 && !fim, "a 0 tem uma guardada, a 5 sai inteira e a 11 ainda pode aparecer: {v:?}");
        let (v, fim) = orfas(&c, &(0..12).map(j).collect::<Vec<_>>());
        assert!(v.is_empty() && fim);
        assert!(da_morte(Path::new("/v/Tsuzuku/Mortes no LoL/x.mp4")) && !da_morte(Path::new("/v/Tsuzuku/League of Legends/Mortes no LoL.mp4")));
    }
}
