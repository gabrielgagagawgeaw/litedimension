//! Cores: a pessoa escolhe fundo e destaque, o resto sai daqui já com contraste pra ler.
pub type C = [f64; 3];

pub fn rgb(h: &str) -> C {
    let h = h.trim_start_matches('#');
    let f = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64;
    [f(0), f(2), f(4)]
}
pub fn hex(c: C) -> String {
    let f = |x: f64| x.round().clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", f(c[0]), f(c[1]), f(c[2]))
}
pub fn mix(a: &str, b: &str, k: f64) -> String {
    let (x, y) = (rgb(a), rgb(b));
    hex([x[0] + (y[0] - x[0]) * k, x[1] + (y[1] - x[1]) * k, x[2] + (y[2] - x[2]) * k])
}
fn lum(h: &str) -> f64 {
    let f = |v: f64| { let v = v / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    let c = rgb(h);
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
pub fn contraste(a: &str, b: &str) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
pub fn melhor(f: &str) -> &'static str { if contraste(f, "#f2f2f2") >= contraste(f, "#0a0a0a") { "#f2f2f2" } else { "#0a0a0a" } }
/// puxa a cor na direção da tinta até dar pra enxergar em cima do fundo
fn visivel(c: &str, bg: &str, min: f64) -> String {
    let ink = melhor(bg);
    (0..=20).map(|i| mix(c, ink, i as f64 / 20.0)).find(|x| contraste(x, bg) >= min).unwrap_or_else(|| ink.into())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tinta { pub bg: String, pub ink: String, pub acc: String, pub acct: String, pub dim: String, pub line: String, pub win: String, pub off: String, pub claro: bool }

pub fn tinta(bg: &str, acc: &str) -> Tinta {
    let ink = melhor(bg); let acc = visivel(acc, bg, 3.0); let mut k = 0.3;
    while k > 0.0 && contraste(&mix(ink, bg, k), &mix(bg, ink, 0.1)) < 4.5 { k -= 0.04 }
    Tinta { bg: bg.into(), ink: ink.into(), acct: melhor(&acc).into(), dim: mix(ink, bg, k.max(0.0)), line: mix(bg, ink, 0.22), win: mix(bg, ink, 0.035), off: mix(bg, ink, 0.2), claro: ink == "#0a0a0a", acc }
}
/// "#rrggbb" com transparência em % pra usar no CSS do GTK
pub fn alfa(h: &str, t: i32) -> String {
    let c = rgb(h);
    format!("rgba({},{},{},{:.3})", c[0], c[1], c[2], 1.0 - t as f64 / 100.0)
}
