//! Brilho e luz noturna. Em notebook usa a luz da tela; em monitor de mesa escurece pela placa de vídeo.
use std::{cell::Cell, fs, path::PathBuf};
use x11rb::{connection::Connection, protocol::randr::ConnectionExt as _};
thread_local! { static B: Cell<i32> = const { Cell::new(100) }; static N: Cell<bool> = const { Cell::new(false) }; }
fn luz() -> Option<(PathBuf, String)> { fs::read_dir("/sys/class/backlight").ok()?.flatten().next().map(|e| (e.path(), e.file_name().to_string_lossy().to_string())) }
fn n(p: PathBuf) -> i32 { fs::read_to_string(p).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0) }
fn arq() -> PathBuf { crate::conf::pasta().join("tela") }
/// na hora de ligar, põe de volta o brilho e a luz noturna que a pessoa deixou
pub fn volta() { let t = fs::read_to_string(arq()).unwrap_or_default(); let mut p = t.split_whitespace(); B.with(|b| b.set(p.next().and_then(|x| x.parse().ok()).unwrap_or(100).clamp(30, 100))); N.with(|b| b.set(p.next() == Some("1"))); if noite() || (luz().is_none() && brilho() < 100) { gama() } }
pub fn brilho() -> i32 { luz().map_or_else(|| B.with(|b| b.get()), |(p, _)| n(p.join("brightness")) * 100 / n(p.join("max_brightness")).max(1)) }
pub fn noite() -> bool { N.with(|n| n.get()) }
fn guarda() { let _ = fs::write(arq(), format!("{} {}", B.with(|b| b.get()), noite() as i32)); }
pub fn poe(v: i32) { if let Some((p, nome)) = luz() { let m = n(p.join("max_brightness")); let x = (m * v.clamp(2, 100) / 100).max(1); crate::ui::saida(&["busctl", "call", "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session", "SetBrightness", "ssu", "backlight", &nome, &x.to_string()], |_, _| {}) } else { B.with(|b| b.set(v.clamp(30, 100))); gama(); guarda() } }
pub fn poe_noite(on: bool) { N.with(|n| n.set(on)); gama(); guarda() }
pub fn pedido(p: &str) { let d: i32 = p.parse().unwrap_or(10); let v = (brilho() + d).clamp(if luz().is_some() { 2 } else { 30 }, 100); poe(v); crate::avisos::osd("bri", v) }
fn gama() {
    let k = if luz().is_some() { 1. } else { B.with(|b| b.get()) as f64 / 100. }; let c = if noite() { [1., 0.8, 0.6] } else { [1., 1., 1.] };
    let _ = (|| -> Option<()> { let (x, s) = x11rb::connect(None).ok()?; let r = x.randr_get_screen_resources_current(x.setup().roots[s].root).ok()?.reply().ok()?; for q in r.crtcs { let t = x.randr_get_crtc_gamma_size(q).ok()?.reply().ok()?.size as usize; if t < 2 { continue } let f = |k2: f64| (0..t).map(|i| (i as f64 / (t - 1) as f64 * 65535. * k * k2) as u16).collect::<Vec<_>>(); x.randr_set_crtc_gamma(q, &f(c[0]), &f(c[1]), &f(c[2])).ok()?; } x.flush().ok() })();
}
