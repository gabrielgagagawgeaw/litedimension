//! O que a pessoa escolheu. Mora em ~/.config/litedimension/visual.json; um preset é só uma cópia disso com nome.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

pub fn dados() -> PathBuf { std::env::var("LITE_DADOS").unwrap_or_else(|_| "/usr/share/litedimension".into()).into() }
pub fn papeis() -> PathBuf { std::env::var("LITE_PAPEIS").unwrap_or_else(|_| "/usr/share/backgrounds/litedimension".into()).into() }
pub fn pasta() -> PathBuf { let p = gtk::glib::user_config_dir().join("litedimension"); let _ = fs::create_dir_all(&p); p }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Widget { pub tipo: String, /** "e" ou "d" empilha na coluna; vazio usa x e y */ pub col: String, pub x: i32, pub y: i32, pub t: i32 }
impl Default for Widget { fn default() -> Self { Widget { tipo: "relogio".into(), col: String::new(), x: 60, y: 90, t: -1 } } }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Visual {
    pub bg: String, pub acc: String, pub papel: String, pub fonte: String, pub tam_fonte: i32, pub estilo: String, pub raio: i32, pub barra: String,
    /// transparência em % da barra, dos widgets e das janelas da Lite Dimension
    pub tb: i32, pub tw: i32, pub tj: i32, pub blur: bool, pub segue: bool, pub icones: String,
    /// 1 nenhuma, 2 esmaecer, 3 círculo, 4 cortina, 5 fatias, 6 persiana, 7 blocos, 8 cubo, 9 derreter, 10 Fix, 11 surpresa
    pub troca: i32, pub animacoes: bool, pub segundos: bool, pub widgets: Vec<Widget>, pub cursor: i32,
}
impl Default for Visual {
    fn default() -> Self {
        let w = |t: &str, c: &str| Widget { tipo: t.into(), col: c.into(), ..Default::default() };
        Visual { bg: "#0a0a0a".into(), acc: "#f2f2f2".into(), papel: "dunas".into(), fonte: "Geist Mono".into(), tam_fonte: 11, estilo: "pixel".into(), raio: 16, barra: "cima".into(),
            tb: 5, tw: 5, tj: 0, blur: true, segue: true, icones: "cor".into(), troca: 10, animacoes: true, segundos: false, cursor: 24,
            widgets: vec![w("relogio", "e"), w("apps", "e"), w("sistema", "e"), w("calendario", "d"), w("liteart", "d")] }
    }
}
impl Visual {
    pub fn arquivo() -> PathBuf { pasta().join("visual.json") }
    pub fn le() -> Self { fs::read_to_string(Self::arquivo()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
    pub fn grava(&self) { grava_json(&Self::arquivo(), self) }
    pub fn tinta(&self) -> crate::cor::Tinta { crate::cor::tinta(&self.bg, &self.acc) }
    /// a fonte dos números grandes: pontinhos no estilo pixel, a do sistema no limpo
    pub fn fonte_hora(&self) -> &str { if self.estilo == "pixel" && self.fonte == "Geist Mono" { "Doto Black" } else { &self.fonte } }
}
/// grava num arquivo do lado e troca de uma vez: se faltar luz no meio, o antigo continua inteiro
pub fn grava_json<T: Serialize>(p: &std::path::Path, v: &T) {
    let t = p.with_extension("novo");
    if let Ok(s) = serde_json::to_string_pretty(v) { if fs::write(&t, s).is_ok() { let _ = fs::rename(&t, p); } }
}
pub fn presets() -> BTreeMap<String, Visual> { fs::read_to_string(pasta().join("presets.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn grava_presets(p: &BTreeMap<String, Visual>) { grava_json(&pasta().join("presets.json"), p) }

/// (nome, fundo, destaque, wallpaper, estilo, fonte, cantos, transparência)
pub const TEMAS: &[(&str, &str, &str, &str, &str, &str, i32, i32)] = &[
    ("Dimensão", "#0a0a0a", "#f2f2f2", "dunas", "pixel", "Geist Mono", 16, 5), ("Papel", "#efefef", "#0a0a0a", "dunas", "pixel", "Geist Mono", 16, 5),
    ("Brasa", "#0d0606", "#ff3b30", "dunas", "pixel", "Geist Mono", 16, 5), ("Deserto", "#1a120b", "#e8a85c", "dunas", "limpo", "Space Grotesk", 20, 25),
    ("Abissal", "#06121c", "#5cc8ff", "mar", "limpo", "Inter", 18, 45), ("Floresta", "#08110c", "#7fd69a", "floresta", "pixel", "Geist Mono", 12, 5),
    ("Órbita", "#0b0714", "#cf7bff", "anel", "limpo", "Space Grotesk", 24, 50), ("Hacker", "#020802", "#3cff6b", "linhas", "pixel", "IBM Plex Mono", 0, 15),
    ("Neve", "#eef3f8", "#2563c9", "montes", "limpo", "Inter", 18, 35), ("Meia-noite", "#0a0d1a", "#8ea2ff", "montes", "pixel", "Geist Mono", 16, 5),
    ("Chiclete", "#fff1f5", "#d6336c", "mar", "limpo", "Nunito", 26, 30), ("Cubo", "#101010", "#f2f2f2", "cubo", "limpo", "Geist Mono", 8, 30),
];
pub const FUNDOS: &[&str] = &["#0a0a0a", "#1b1b1f", "#0d0606", "#1a120b", "#08110c", "#06121c", "#0b0714", "#efefef", "#fff1f5", "#eef3f8"];
pub const DESTAQUES: &[&str] = &["#f2f2f2", "#0a0a0a", "#ff3b30", "#ff8a3d", "#ffd23f", "#3cff6b", "#7fd69a", "#5cc8ff", "#2563c9", "#8ea2ff", "#cf7bff", "#d6336c"];
pub const FONTES: &[&str] = &["Geist Mono", "IBM Plex Mono", "Inter", "Space Grotesk", "Nunito", "Atkinson Hyperlegible", "Pixelify Sans"];

#[derive(Deserialize, Clone, Debug)]
pub struct Desenho { pub nome: String, pub ext: String, pub bg: String, pub acc: String, pub font: String, pub sty: String, pub raio: i32 }
#[derive(Deserialize, Clone, Debug)]
pub struct Foto { pub nome: String, pub autor: String, pub v: (String, String, String, String, i32) }
#[derive(Deserialize, Default)]
pub struct Acervo { pub desenhos: BTreeMap<String, Desenho>, pub fotos: BTreeMap<String, Foto> }
pub fn acervo() -> Acervo { fs::read_to_string(papeis().join("info.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn nome_fonte(k: &str) -> &'static str { match k { "plex" => "IBM Plex Mono", "inter" => "Inter", "grotesk" => "Space Grotesk", "nunito" => "Nunito", "atkinson" => "Atkinson Hyperlegible", "pixel" => "Pixelify Sans", _ => "Geist Mono" } }
/// estes são só pontinhos: ganham as cores do tema em vez das originais
pub const PONTILHADOS: &[&str] = &["dunas", "mar", "montes", "floresta", "anel", "linhas", "cubo", "luar"];
