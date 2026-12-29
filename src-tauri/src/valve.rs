//! Jogadas do Counter-Strike 2 e do Dota 2. O proprio jogo avisa o app, pelo recurso oficial da Valve
//! (Game State Integration): um arquivo de texto na pasta dele diz para onde mandar os avisos.
//! Nada e lido da memoria do jogo, e o arquivo sai quando a pessoa desliga.
use crate::grava::{self, SEG};
use crate::lol::Lance;
use crate::{db, stores, sys, App};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tiny_http::{Response, Server};

pub const PORTA: u16 = 47815;
const ARQ: &str = "gamestate_integration_tsuzuku.cfg";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jogo {
    Cs,
    Dota,
}
impl Jogo {
    pub const TODOS: [Jogo; 2] = [Jogo::Cs, Jogo::Dota];
    pub fn exe(self) -> &'static str {
        match self { Jogo::Cs => "cs2.exe", Jogo::Dota => "dota2.exe" }
    }
    pub fn app(self) -> &'static str {
        match self { Jogo::Cs => "730", Jogo::Dota => "570" }
    }
    pub fn nome(self) -> &'static str {
        match self { Jogo::Cs => "Counter-Strike 2", Jogo::Dota => "Dota 2" }
    }
    fn chave(self) -> &'static str {
        match self { Jogo::Cs => "g_cs2", Jogo::Dota => "g_dota" }
    }
    /// A pasta do jogo dentro da biblioteca da Steam, e a dos arquivos de configuracao.
    fn pastas(self) -> (&'static str, &'static str) {
        match self {
            Jogo::Cs => ("steamapps/common/Counter-Strike Global Offensive/game/csgo", "cfg"),
            Jogo::Dota => ("steamapps/common/dota 2 beta/game/dota", "cfg/gamestate_integration"),
        }
    }
    fn i(self) -> usize {
        self as usize
    }
}

/// O que vale clipe.
#[derive(Clone, Debug, PartialEq)]
pub struct Regras {
    pub cs: u64,
    pub dota: u64,
    pub luta: bool,
}
impl Regras {
    pub fn le(s: Option<String>) -> Regras {
        let v: Value = s.and_then(|x| serde_json::from_str(&x).ok()).unwrap_or_default();
        Regras { cs: v["cs"].as_u64().unwrap_or(3), dota: v["dota"].as_u64().unwrap_or(2), luta: v["luta"].as_bool().unwrap_or(true) }
    }
}
impl Default for Regras {
    fn default() -> Self {
        Regras::le(None)
    }
}

/* ---------- Counter-Strike 2 ---------- */

/// Os abates de um round. O jogo so conta os seus.
#[derive(Default)]
pub struct Cs {
    round: i64,
    abates: u64,
    /// os que ainda nao viraram clipe
    novos: Vec<i64>,
    mapa: String,
    dupla: bool,
    /// 5 contra 5: cinco abates sao o time inteiro
    cinco: bool,
    acabou: Option<i64>,
}

const MAXIMO: i64 = 75 * SEG; // o gravador guarda pelo menos 105 segundos

impl Cs {
    pub fn passo(&mut self, agora: i64, v: &Value, r: &Regras) -> Option<Lance> {
        let (m, p) = (&v["map"], &v["player"]);
        let modo = m["mode"].as_str().unwrap_or("");
        // sem partida, aquecimento ou modo sem round
        if m["phase"] != "live" || ["deathmatch", "gungameprogressive", "training"].contains(&modo) {
            let l = self.fecha(r);
            self.abates = 0;
            return l;
        }
        let round = m["round"].as_i64().unwrap_or(0);
        let mut sai = None;
        // morto, o jogo passa a mostrar quem voce assiste
        let eu = p["steamid"].is_string() && p["steamid"] == v["provider"]["steamid"];
        let k = p["state"]["round_kills"].as_u64().filter(|_| eu);
        // o numero do round pode mudar ja no fim dele, com gente ainda viva
        let viva = v["round"]["phase"] == "live" && (round != self.round || self.acabou.is_some());
        if viva || v["round"]["phase"] == "freezetime" || k.is_some_and(|k| k < self.abates) {
            sai = self.fecha(r);
            (self.abates, self.acabou) = (0, None);
        }
        self.round = round;
        self.mapa = mapa(m["name"].as_str().unwrap_or(""));
        self.dupla = modo == "scrimcomp2v2";
        self.cinco = modo == "competitive";
        if let Some(k) = k {
            for _ in self.abates..k.min(self.abates + 5) {
                self.novos.push(agora);
            }
            self.abates = k;
        }
        if v["round"]["phase"] == "over" {
            self.acabou.get_or_insert(agora);
        }
        if !eu && p.is_object() || eu && p["state"]["health"] == 0 {
            sai = sai.or(self.fecha(r));
        }
        sai
    }

    /// O round acabou ha pouco, ou a jogada ja durou o que cabe num clipe.
    pub fn espera(&mut self, agora: i64, r: &Regras) -> Option<Lance> {
        let fim = self.acabou.is_some_and(|t| agora - t > 4 * SEG);
        let longa = self.novos.first().is_some_and(|t| agora - t > MAXIMO);
        if fim || longa { self.fecha(r) } else { None }
    }

    pub fn fecha(&mut self, r: &Regras) -> Option<Lance> {
        let l = std::mem::take(&mut self.novos);
        let (de, ate) = (*l.first()?, *l.last()?);
        let min = if self.dupla { r.cs.min(2) } else { r.cs };
        if r.cs == 0 || self.abates < min {
            return None;
        }
        let nome = match self.abates { 5.. if self.cinco => "Ace".into(), 2 if self.dupla => "Ace no Braço Direito".into(), n => format!("{n} abates no round") };
        Some(Lance { de: de - 10 * SEG, ate: ate + 5 * SEG, nome: if self.mapa.is_empty() { nome } else { format!("{nome}, {}", self.mapa) } })
    }
}

/// "de_dust2" vira "Dust2".
fn mapa(n: &str) -> String {
    let n = n.rsplit('/').next().unwrap_or("");
    let n = n.split_once('_').map_or(n, |x| x.1);
    bonito(n)
}

fn bonito(n: &str) -> String {
    n.split('_').filter(|p| !p.is_empty()).map(|p| {
        let mut c = p.chars();
        c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}

/* ---------- Dota 2 ---------- */

#[derive(Default)]
pub struct Dota {
    partida: String,
    /// abates e assistencias na ultima leitura
    antes: Option<(u64, u64, i64)>,
    /// hora e se foi abate
    acoes: Vec<(i64, bool)>,
    aberto: Option<Luta>,
    heroi: String,
}

#[derive(Debug)]
struct Luta {
    ini: i64,
    ult: i64,
    multi: usize,
    luta: bool,
}

/// O tempo entre um abate e outro para contar como sequencia, como no jogo.
const JUNTO: i64 = 18 * SEG;
/// Varias assistencias neste tempo: foi uma luta de time.
const LUTA: i64 = 20 * SEG;

impl Dota {
    pub fn passo(&mut self, agora: i64, v: &Value, r: &Regras) -> Option<Lance> {
        let (m, p) = (&v["map"], &v["player"]);
        // assistindo ou no replay, `player` traz os dez jogadores
        let (Some(k), Some(a)) = (p["kills"].as_u64(), p["assists"].as_u64()) else { return self.espera(agora) };
        let partida = m["matchid"].as_str().unwrap_or("").to_string();
        let mut sai = None;
        if m["game_state"] != "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS" || partida != self.partida {
            sai = self.fecha();
            (self.antes, self.partida) = (None, partida);
            self.acoes.clear();
        }
        if let Some(h) = v["hero"]["name"].as_str() {
            self.heroi = heroi(h);
        }
        // a primeira leitura, ou depois de um buraco, so serve de ponto de partida
        let antes = self.antes.filter(|x| k >= x.0 && a >= x.1 && agora - x.2 < 60 * SEG);
        self.antes = Some((k, a, agora));
        let Some((k0, a0, _)) = antes else { return sai };
        let novas = (k0..k).map(|_| true).chain((a0..a).map(|_| false)).take(10);
        for abate in novas {
            self.acoes.push((agora, abate));
            self.olha(agora, r);
        }
        self.acoes.retain(|x| agora - x.0 < 90 * SEG);
        sai.or(self.espera(agora))
    }

    fn olha(&mut self, agora: i64, r: &Regras) {
        // a sequencia de abates que termina agora
        let (mut multi, mut ini, mut ult) = (0, agora, agora);
        if self.acoes.last().is_some_and(|x| x.1) {
            for (t, _) in self.acoes.iter().rev().filter(|x| x.1) {
                if ult - t > JUNTO {
                    break;
                }
                (multi, ini, ult) = (multi + 1, *t, *t);
            }
        }
        let vale = r.dota > 0 && multi as u64 >= r.dota;
        let l: Vec<_> = self.acoes.iter().filter(|x| agora - x.0 <= LUTA).collect();
        let luta = r.luta && l.len() >= 4 && l.iter().filter(|x| !x.1).count() >= 3;
        if let Some(a) = &mut self.aberto {
            a.ult = agora; // qualquer acao segura o clipe aberto
        }
        if vale || luta {
            let ini = if vale { ini } else { agora }.min(if luta { l[0].0 } else { agora });
            let a = self.aberto.get_or_insert(Luta { ini, ult: agora, multi: 0, luta: false });
            a.ini = a.ini.min(ini);
            a.luta |= luta;
            if vale {
                a.multi = a.multi.max(multi);
            }
        }
    }

    pub fn espera(&mut self, agora: i64) -> Option<Lance> {
        let a = self.aberto.as_ref()?;
        // enquanto a sequencia ainda pode crescer, espera o proximo abate
        let t = if (1..5).contains(&a.multi) { JUNTO + SEG } else { 11 * SEG };
        if agora - a.ult > t || agora - a.ini > MAXIMO { self.fecha() } else { None }
    }

    pub fn fecha(&mut self) -> Option<Lance> {
        let a = self.aberto.take()?;
        let n = |abate: bool| self.acoes.iter().filter(|x| x.1 == abate && x.0 >= a.ini && x.0 <= a.ult).count();
        let (k, s) = (n(true), n(false));
        self.acoes.retain(|x| x.0 > a.ult); // uma acao so entra num clipe
        let mut l: Vec<String> = vec![];
        match a.multi { 0 | 1 => {} 2 => l.push("Double kill".into()), 3 => l.push("Triple kill".into()), 4 => l.push("Ultra kill".into()), _ => l.push("Rampage".into()) }
        if a.luta {
            if l.is_empty() && k > 0 {
                l.push(format!("{k} {}", if k == 1 { "abate" } else { "abates" }));
            }
            l.push(format!("{s} assistências"));
        }
        let de = if self.heroi.is_empty() { String::new() } else { format!(" de {}", self.heroi) };
        Some(Lance { de: a.ini - 10 * SEG, ate: a.ult + 5 * SEG, nome: l.join(" e ") + &de })
    }
}

/// O nome que aparece no jogo. Varios herois tem um nome antigo por dentro.
fn heroi(n: &str) -> String {
    let n = n.trim_start_matches("npc_dota_hero_");
    let x = [("nevermore", "Shadow Fiend"), ("skeleton_king", "Wraith King"), ("zuus", "Zeus"), ("queenofpain", "Queen of Pain"), ("antimage", "Anti-Mage"), ("necrolyte", "Necrophos"), ("furion", "Nature's Prophet"),
        ("windrunner", "Windranger"), ("rattletrap", "Clockwerk"), ("life_stealer", "Lifestealer"), ("obsidian_destroyer", "Outworld Destroyer"), ("shredder", "Timbersaw"), ("magnataur", "Magnus"), ("wisp", "Io"),
        ("treant", "Treant Protector"), ("centaur", "Centaur Warrunner"), ("doom_bringer", "Doom"), ("vengefulspirit", "Vengeful Spirit"), ("abyssal_underlord", "Underlord"), ("keeper_of_the_light", "Keeper of the Light")];
    x.iter().find(|x| x.0 == n).map(|x| x.1.to_string()).unwrap_or_else(|| bonito(n))
}

/* ---------- os avisos que chegam ---------- */

#[derive(Default)]
struct Tudo {
    r: Option<Regras>,
    cs: Cs,
    dota: Dota,
    prontos: [Vec<Lance>; 2],
    /// quando cada jogo deu noticia pela ultima vez, em segundos
    vistos: [i64; 2],
}
static T: Mutex<Option<Tudo>> = Mutex::new(None);
static SERV: Mutex<Option<Arc<Server>>> = Mutex::new(None);

fn com<X>(f: impl FnOnce(&mut Tudo) -> X) -> X {
    f(T.lock().unwrap().get_or_insert_with(Tudo::default))
}

fn chega(v: &Value) {
    let j = match v["provider"]["appid"].as_i64() { Some(730) => Jogo::Cs, Some(570) => Jogo::Dota, _ => return };
    let agora = grava::agora();
    com(|t| {
        let r = t.r.clone().unwrap_or_default();
        t.vistos[j.i()] = db::now();
        let l = match j { Jogo::Cs => t.cs.passo(agora, v, &r), Jogo::Dota => t.dota.passo(agora, v, &r) };
        t.prontos[j.i()].extend(l);
    });
}

/// As jogadas prontas para virar clipe. `fim`: o jogo fechou, entao o que estiver aberto tambem sai.
pub fn tira(j: Jogo, fim: bool) -> Vec<Lance> {
    let agora = grava::agora();
    com(|t| {
        let r = t.r.clone().unwrap_or_default();
        let l = match (j, fim) {
            (Jogo::Cs, false) => t.cs.espera(agora, &r),
            (Jogo::Cs, true) => t.cs.fecha(&r),
            (Jogo::Dota, false) => t.dota.espera(agora),
            (Jogo::Dota, true) => t.dota.fecha(),
        };
        t.prontos[j.i()].extend(l);
        std::mem::take(&mut t.prontos[j.i()])
    })
}

/// Comeca a gravar uma partida: o que ficou de antes nao esta mais na memoria.
pub fn comeca(j: Jogo) {
    com(|t| {
        match j { Jogo::Cs => t.cs = Cs::default(), Jogo::Dota => {
                // o placar que o jogo ja contou continua valendo de ponto de partida
                t.dota.aberto = None;
                t.dota.acoes.clear();
            }
        }
        t.prontos[j.i()].clear();
    });
}

pub fn tem_aberto(j: Jogo) -> bool {
    com(|t| match j { Jogo::Cs => !t.cs.novos.is_empty(), Jogo::Dota => t.dota.aberto.is_some() })
}

fn ouve(senha: String) {
    let mut g = SERV.lock().unwrap();
    if g.is_some() {
        return;
    }
    let Ok(s) = Server::http(("127.0.0.1", PORTA)) else { return }; // tenta na proxima volta
    let s = Arc::new(s);
    *g = Some(s.clone());
    std::thread::spawn(move || {
        for mut r in s.incoming_requests() {
            let mut b = String::new();
            let leu = *r.method() == tiny_http::Method::Post && std::io::Read::read_to_string(&mut std::io::Read::take(r.as_reader(), 512 << 10), &mut b).is_ok();
            let v: Value = if leu { serde_json::from_str(&b).unwrap_or_default() } else { Value::Null };
            let certo = v["auth"]["token"] == senha.as_str();
            // responde antes de pensar: o jogo nao espera por nos
            let _ = r.respond(Response::empty(if certo { 200 } else { 403 }));
            if certo {
                chega(&v);
            }
        }
    });
}

/* ---------- o arquivo na pasta do jogo ---------- */

fn pasta(j: Jogo) -> Option<PathBuf> {
    let (d, _) = j.pastas();
    stores::bibliotecas(&sys::steam_dir()?).into_iter().map(|l| l.join(d)).find(|p| p.is_dir())
}

fn texto(j: Jogo, senha: &str) -> String {
    // so o necessario: quanto menos o jogo manda, menos ele trabalha
    let (pausa, dados) = match j {
        Jogo::Cs => ("0.1", &["provider", "map", "round", "player_id", "player_state"][..]),
        Jogo::Dota => ("0.25", &["provider", "map", "player", "hero"][..]),
    };
    let dados: String = dados.iter().map(|d| format!("\t\t\"{d}\"\t\"1\"\r\n")).collect();
    format!("\"Tsuzuku\"\r\n{{\r\n\t\"uri\"\t\"http://127.0.0.1:{PORTA}/\"\r\n\t\"timeout\"\t\"1.1\"\r\n\t\"buffer\"\t\"{pausa}\"\r\n\t\"throttle\"\t\"{pausa}\"\r\n\t\"heartbeat\"\t\"15.0\"\r\n\t\"auth\"\r\n\t{{\r\n\t\t\"token\"\t\"{senha}\"\r\n\t}}\r\n\t\"data\"\r\n\t{{\r\n{dados}\t}}\r\n}}\r\n")
}

fn arruma(d: &Path, j: Jogo, liga: bool, senha: &str) -> std::io::Result<()> {
    let p = d.join(j.pastas().1).join(ARQ);
    if !liga {
        return if p.exists() { std::fs::remove_file(p) } else { Ok(()) };
    }
    let t = texto(j, senha);
    if std::fs::read_to_string(&p).ok().as_deref() == Some(&t) {
        return Ok(());
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, t)
}

/// Este jogo esta escolhido em Ajustes? No Dota so quando a pessoa liga: o recurso pode custar quadros.
fn quer(c: &rusqlite::Connection, j: Jogo) -> bool {
    match db::setting(c, j.chave()).as_deref() { Some("1") => true, Some(_) => false, None => j == Jogo::Cs }
}

/// Deixa os arquivos e o ouvido do app de acordo com as escolhas.
pub fn ajusta(a: &App) {
    let (grava, q, senha) = {
        let c = a.db.lock().unwrap();
        com(|t| t.r = Some(Regras::le(db::setting(&c, "g_valve"))));
        let senha = db::setting(&c, "g_senha").unwrap_or_else(|| {
            let s: String = std::iter::repeat_with(fastrand::alphanumeric).take(24).collect();
            let _ = db::set_setting(&c, "g_senha", &s);
            s
        });
        (db::setting(&c, "grava").as_deref() == Some("1"), Jogo::TODOS.map(|j| quer(&c, j)), senha)
    };
    let mut algum = false;
    for j in Jogo::TODOS {
        let Some(d) = pasta(j) else { continue };
        let on = grava && q[j.i()];
        algum |= on && arruma(&d, j, on, &senha).is_ok();
        if !on {
            let _ = arruma(&d, j, false, "");
        }
    }
    if algum {
        ouve(senha);
    } else if let Some(s) = SERV.lock().unwrap().take() {
        s.unblock();
    }
}

/// A janela de um destes jogos, se estiver aberta e escolhida.
pub fn procura(a: &App) -> Option<(grava::Alvo, String, Jogo)> {
    let q = { let c = a.db.lock().unwrap(); Jogo::TODOS.map(|j| quer(&c, j)) };
    let (j, x) = Jogo::TODOS.into_iter().filter(|j| q[j.i()]).find_map(|j| Some((j, grava::janela(&[j.exe().into()])?)))?;
    let n: Option<String> = a.db.lock().unwrap().query_row("SELECT title FROM items WHERE source='steam' AND source_id=?1", [j.app()], |r| r.get(0)).ok();
    Some((x, n.unwrap_or(j.nome().into()), j))
}

/// As opcoes de inicializacao de um jogo, em qualquer conta da Steam deste PC.
fn opcao(t: &str, app: &str) -> Option<String> {
    let (mut path, mut last): (Vec<String>, String) = (vec![], String::new());
    for l in t.lines().map(str::trim) {
        if l == "{" {
            path.push(std::mem::take(&mut last).to_lowercase());
        } else if l == "}" {
            path.pop();
        } else {
            let p: Vec<&str> = l.splitn(4, '"').collect();
            last = p.get(1).unwrap_or(&"").to_string();
            if let (true, Some(v), [.., apps, id]) = (last.eq_ignore_ascii_case("LaunchOptions"), p.get(3), &path[..]) {
                if apps == "apps" && id == app {
                    return Some(v.trim().trim_start_matches('"').trim_end_matches('"').to_string());
                }
            }
        }
    }
    None
}

fn dota_ligado() -> bool {
    let Some(d) = sys::steam_dir() else { return false };
    std::fs::read_dir(d.join("userdata")).into_iter().flatten().flatten().any(|u| {
        std::fs::read(u.path().join("config").join("localconfig.vdf")).ok()
            .and_then(|b| opcao(&String::from_utf8_lossy(&b), Jogo::Dota.app())).is_some_and(|o| o.split_whitespace().any(|x| x.eq_ignore_ascii_case("-gamestateintegration")))
    })
}

pub fn estado(a: &App) -> Value {
    let q = { let c = a.db.lock().unwrap(); Jogo::TODOS.map(|j| quer(&c, j)) };
    let vistos = com(|t| t.vistos);
    json!(Jogo::TODOS.iter().filter_map(|j| {
        let d = pasta(*j)?;
        Some(json!({"id": j.chave(), "nome": j.nome(), "liga": q[j.i()], "arquivo": d.join(j.pastas().1).join(ARQ).exists(), "visto": vistos[j.i()],
            "aberto": grava::janela(&[j.exe().into()]).is_some(), "opcao": *j == Jogo::Cs || dota_ligado()}))
    }).collect::<Vec<_>>())
}

/// Confere de tempos em tempos: uma atualizacao grande do jogo pode apagar o arquivo.
pub const VOLTA: Duration = Duration::from_secs(300);

#[cfg(test)]
mod tests {
    use super::*;

    fn cs(round: i64, fase: &str, k: u64, vida: i64) -> Value {
        json!({"provider": {"appid": 730, "steamid": "7"}, "map": {"mode": "competitive", "name": "de_mirage", "phase": "live", "round": round}, "round": {"phase": fase}, "player": {"steamid": "7", "team": "CT", "state": {"health": vida, "round_kills": k}}})
    }

    #[test]
    fn abates_no_round() {
        let (mut c, r) = (Cs::default(), Regras::default());
        let s = |x: i64| 1000 * SEG + x * SEG;
        for (t, k) in [(0, 0), (10, 1), (14, 2), (14, 2), (30, 3)] {
            assert!(c.passo(s(t), &cs(4, "live", k, 80), &r).is_none());
        }
        assert!(c.espera(s(33), &r).is_none(), "o round ainda nao acabou");
        // mais um depois do fim do round tambem conta
        assert!(c.passo(s(34), &cs(5, "over", 3, 80), &r).is_none());
        assert!(c.passo(s(35), &cs(5, "over", 4, 80), &r).is_none());
        let l = c.espera(s(39), &r).unwrap();
        assert_eq!(l, Lance { de: s(0), ate: s(40), nome: "4 abates no round, Mirage".into() });
        assert!(c.passo(s(45), &cs(5, "freezetime", 0, 100), &r).is_none() && c.espera(s(99), &r).is_none());

        // ace: sai assim que o proximo round comeca
        for k in 1..=5 {
            assert!(c.passo(s(100 + k as i64), &cs(5, "live", k, 50), &r).is_none());
        }
        assert_eq!(c.passo(s(110), &cs(6, "freezetime", 0, 100), &r).unwrap().nome, "Ace, Mirage");

        // morreu com 3: sai na hora. dois abates nao valem
        for k in 1..=3 {
            c.passo(s(200 + k as i64), &cs(6, "live", k, 50), &r);
        }
        assert!(c.passo(s(205), &cs(6, "live", 3, 0), &r).is_some());
        // agora assistindo outro, que tem 4 abates: nao sao meus
        let mut v = cs(6, "live", 4, 90);
        v["player"]["steamid"] = json!("8");
        assert!(c.passo(s(206), &v, &r).is_none() && c.passo(s(220), &cs(7, "freezetime", 0, 100), &r).is_none());
        c.passo(s(230), &cs(7, "live", 2, 50), &r);
        assert!(c.passo(s(240), &cs(8, "freezetime", 0, 100), &r).is_none());

        // aquecimento e mata-mata
        let mut v = cs(0, "live", 5, 100);
        v["map"]["phase"] = json!("warmup");
        assert!(c.passo(s(300), &v, &r).is_none() && c.novos.is_empty());
        v["map"] = json!({"phase": "live", "mode": "deathmatch"});
        assert!(c.passo(s(301), &v, &r).is_none() && c.novos.is_empty());
        // round muito longo: nao pode passar do que o gravador guarda
        for (t, k) in [(400, 1), (430, 2), (470, 3)] {
            c.passo(s(t), &cs(9, "live", k, 60), &r);
        }
        assert!(c.espera(s(474), &r).is_none());
        assert_eq!(c.espera(s(476), &r).unwrap().de, s(390));
        assert_eq!(c.passo(s(480), &cs(10, "freezetime", 0, 100), &r), None);
    }

    fn dota(k: u64, a: u64) -> Value {
        json!({"provider": {"appid": 570}, "map": {"matchid": "9", "game_state": "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"}, "player": {"kills": k, "deaths": 0, "assists": a}, "hero": {"name": "npc_dota_hero_crystal_maiden"}})
    }

    #[test]
    fn sequencias_e_lutas() {
        let r = Regras::default();
        let s = |x: i64| 1000 * SEG + x * SEG;
        // o app abriu no meio da partida: os 7 abates de antes nao contam
        let mut d = Dota::default();
        assert!(d.passo(s(0), &dota(7, 3), &r).is_none() && d.acoes.is_empty());
        for (t, k) in [(10, 8), (25, 9), (40, 10)] {
            assert!(d.passo(s(t), &dota(k, 3), &r).is_none());
        }
        let l = d.espera(s(60)).unwrap();
        assert_eq!(l, Lance { de: s(0), ate: s(45), nome: "Triple kill de Crystal Maiden".into() });
        // abates longe um do outro nao sao sequencia
        d.passo(s(100), &dota(11, 3), &r);
        d.passo(s(130), &dota(12, 3), &r);
        assert!(d.espera(s(170)).is_none() && d.aberto.is_none());
        // ultra kill espera o quinto
        d.passo(s(180), &dota(12, 3), &r);
        for (t, k) in [(200, 13), (205, 14), (210, 15), (215, 16)] {
            d.passo(s(t), &dota(k, 3), &r);
        }
        assert!(d.espera(s(230)).is_none());
        d.passo(s(232), &dota(17, 3), &r);
        assert_eq!(d.espera(s(244)).unwrap().nome, "Rampage de Crystal Maiden");
        d.passo(s(280), &dota(17, 3), &r);
        // suporte: 1 abate e 3 assistencias em 12 segundos
        for (t, k, a) in [(300, 17, 4), (304, 18, 4), (308, 18, 5), (312, 18, 6)] {
            d.passo(s(t), &dota(k, a), &r);
        }
        let l = d.espera(s(330)).unwrap();
        assert_eq!((l.nome.as_str(), l.de), ("1 abate e 3 assistências de Crystal Maiden", s(290)));
        // o que ja virou clipe nao conta de novo
        d.passo(s(331), &dota(19, 6), &r);
        assert!(d.aberto.is_none());
        // tudo num aviso so
        d.passo(s(360), &dota(19, 6), &r);
        d.passo(s(400), &dota(21, 9), &r);
        assert_eq!(d.espera(s(420)).unwrap().nome, "Double kill e 3 assistências de Crystal Maiden");
        // desligado
        let r0 = Regras { dota: 0, luta: false, ..r.clone() };
        d.passo(s(450), &dota(21, 9), &r0);
        d.passo(s(500), &dota(26, 20), &r0);
        assert!(d.aberto.is_none());
        // assistindo: vem os dez jogadores
        let v = json!({"map": {}, "player": {"team2": {"player0": {"kills": 9}}}});
        assert!(d.passo(s(600), &v, &r).is_none());
        assert_eq!(heroi("npc_dota_hero_nevermore"), "Shadow Fiend");
        assert_eq!((mapa("de_dust2"), mapa("cs_office"), mapa("workshop/123/de_cache_new")), ("Dust2".into(), "Office".into(), "Cache New".into()));
    }

    #[test]
    fn arquivo_do_jogo() {
        let d = std::env::temp_dir().join(format!("tg-valve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("cfg")).unwrap();
        std::fs::write(d.join("cfg/autoexec.cfg"), "meu").unwrap();
        for j in Jogo::TODOS {
            arruma(&d, j, true, "abc").unwrap();
            let p = d.join(j.pastas().1).join(ARQ);
            let t = std::fs::read_to_string(&p).unwrap();
            assert!(t.contains("\"token\"\t\"abc\"") && t.contains("47815") && t.matches('{').count() == t.matches('}').count(), "{t}");
            arruma(&d, j, false, "").unwrap();
            assert!(!p.exists());
        }
        assert_eq!(std::fs::read_to_string(d.join("cfg/autoexec.cfg")).unwrap(), "meu");
        let _ = std::fs::remove_dir_all(d);
        let t = "\"UserLocalConfigStore\"\n{\n\"Software\"\n{\n\"Valve\"\n{\n\"Steam\"\n{\n\"apps\"\n{\n\"730\"\n{\n\"LaunchOptions\"\t\t\"-novid\"\n}\n\"570\"\n{\n\"LastPlayed\"\t\"1\"\n\"LaunchOptions\"\t\t\"-novid -gamestateintegration\"\n}\n}\n}\n}\n}\n}";
        assert_eq!((opcao(t, "570").as_deref(), opcao(t, "10")), (Some("-novid -gamestateintegration"), None));
    }
}
