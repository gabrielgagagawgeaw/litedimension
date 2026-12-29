//! Volume pelo PipeWire (wpctl) e os botões de tocar música (MPRIS).
use crate::ui::*;
use gtk::{gio, glib::{self, prelude::*}};
use std::cell::RefCell;
#[derive(Clone, Default, PartialEq)] pub struct Som { pub vol: i32, pub mudo: bool, pub tem: bool }
thread_local! { static S: RefCell<Som> = RefCell::new(Som::default()); }
pub fn agora() -> Som { S.with(|s| s.borrow().clone()) }
pub fn icone(s: &Som) -> &'static str { if s.mudo || s.vol == 0 { "vol0" } else if s.vol < 50 { "vol1" } else { "vol2" } }
const SAI: &str = "@DEFAULT_AUDIO_SINK@";
pub fn le() { le_e(|| {}) }
pub fn le_e(f: impl FnOnce() + 'static) { saida(&["wpctl", "get-volume", SAI], move |ok, t| { let v = t.split_whitespace().nth(1).and_then(|x| x.parse::<f64>().ok()); S.with(|s| *s.borrow_mut() = Som { vol: (v.unwrap_or(0.) * 100.).round() as i32, mudo: t.contains("MUTED"), tem: ok && v.is_some() }); crate::barra::botao(); f() }) }
pub fn poe(v: i32) { let t = format!("{}%", v.clamp(0, 100)); saida(&["wpctl", "set-volume", SAI, &t], |_, _| {}); if agora().mudo { saida(&["wpctl", "set-mute", SAI, "0"], |_, _| {}) } S.with(|s| { let mut s = s.borrow_mut(); s.vol = v; s.mudo = false }); crate::barra::botao() }
pub fn mudo() { saida(&["wpctl", "set-mute", SAI, "toggle"], |_, _| le()) }
pub fn pedido(p: &str) { let p = p.to_string(); let fim = || le_e(|| { let s = agora(); crate::avisos::osd(icone(&s), if s.mudo { 0 } else { s.vol }) }); if p == "mudo" { saida(&["wpctl", "set-mute", SAI, "toggle"], move |_, _| fim()) } else { let n = p[p.len().min(1)..].to_string(); let t = format!("{n}%{}", if p.starts_with('-') { '-' } else { '+' }); saida(&["sh", "-c", &format!("wpctl set-mute {SAI} 0; wpctl set-volume -l 1 {SAI} {t}")], move |_, _| fim()) } }
async fn tocador() -> Option<(gio::DBusConnection, String)> { let c = gio::bus_get_future(gio::BusType::Session).await.ok()?; let r = c.call_future(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames", None, None, gio::DBusCallFlags::NONE, 1000).await.ok()?; let n: Vec<String> = r.child_value(0).get()?; n.into_iter().find(|n| n.starts_with("org.mpris.MediaPlayer2.")).map(|n| (c, n)) }
/// (nome, artista, tocando agora)
pub async fn tocando() -> Option<(String, String, bool)> {
    let (c, n) = tocador().await?; let r = c.call_future(Some(&n), "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", "GetAll", Some(&("org.mpris.MediaPlayer2.Player",).to_variant()), None, gio::DBusCallFlags::NONE, 1000).await.ok()?; let d = glib::VariantDict::new(Some(&r.child_value(0))); let m = d.lookup_value("Metadata", None)?; let m = glib::VariantDict::new(Some(&m)); let t: String = m.lookup("xesam:title").ok()??; let a: Vec<String> = m.lookup("xesam:artist").ok().flatten().unwrap_or_default(); if t.is_empty() { return None } Some((t, a.join(", "), d.lookup::<String>("PlaybackStatus").ok().flatten().is_some_and(|s| s == "Playing")))
}
pub fn toca(m: &'static str) { glib::MainContext::default().spawn_local(async move { if let Some((c, n)) = tocador().await { let _ = c.call_future(Some(&n), "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", m, None, None, gio::DBusCallFlags::NONE, 2000).await; } }); }
