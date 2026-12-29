//! A barra: menu, áreas de trabalho, janelas abertas, relógio, bandeja e painel rápido.
use crate::{bandeja, casa, mesa, rede, sis, som, ui::*, widgets::tique, x};
use gtk::{gdk, glib::{self, Propagation}, prelude::*};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub const ALT: i32 = 46;
struct Barra { win: gtk::Window, areas: gtk::Box, jan: gtk::Box, bot: gtk::Button, band: gtk::Box }
thread_local! { static B: RefCell<Option<Rc<Barra>>> = const { RefCell::new(None) }; static ICO: RefCell<HashMap<String, Option<gtk::gio::Icon>>> = RefCell::new(HashMap::new()); static VISTO: RefCell<x::Estado> = RefCell::new(x::Estado::default()); }
fn b() -> Option<Rc<Barra>> { B.with(|b| b.borrow().clone()) }
pub fn refaz() { abre() }

pub fn abre() {
    if let Some(v) = B.with(|b| b.borrow_mut().take()) { bandeja::solta(&v.band); unsafe { v.win.destroy() } } let v = casa::v(); let (g, esc) = mesa::principal(); let w = gtk::Window::new(gtk::WindowType::Toplevel); w.set_type_hint(gdk::WindowTypeHint::Dock); w.set_title("Barra"); w.set_decorated(false); w.set_resizable(false); w.set_accept_focus(false); w.stick(); w.set_keep_above(true); w.set_app_paintable(true); vidro(&w);
    let larg = g.width() - mesa::VAO * 2; w.set_size_request(larg, ALT); let y = if v.barra == "cima" { g.y() + mesa::VAO } else { g.y() + g.height() - mesa::VAO - ALT }; w.move_(g.x() + mesa::VAO, y);
    let c = classe(lado(2), "lite barra"); let (e, m, d) = (lado(4), lado(8), lado(4)); let logo = gtk::Button::new(); { let l = lado(9); l.pack_start(&cubo(21), false, false, 0); if g.width() > 1100 { l.pack_start(&txt("Lite Dimension", ""), false, false, 0) } logo.add(&l); } classe(logo.clone(), "on logo"); nome(&logo, "Menu de apps (Super)"); logo.connect_clicked(|_| crate::menu::vira());
    let (areas, jan) = (lado(6), lado(2)); jan.set_margin_start(6); e.pack_start(&logo, false, false, 0); e.pack_start(&areas, false, false, 2); e.pack_start(&jan, false, false, 0);
    let hora = gtk::Button::new(); let (h, dd) = (txt("", "forte"), txt("", "dim peq")); m.pack_start(&h, false, false, 0); m.pack_start(&dd, false, false, 0); hora.add(&m); nome(&hora, "Avisos e painel"); hora.connect_clicked(|_| crate::painel::vira());
    let seg = v.segundos; tique(&hora, 1000, false, move || { let a = sis::agora(); let t = if seg { format!("{:02}:{:02}:{:02}", a.h, a.m, a.s) } else { format!("{:02}:{:02}", a.h, a.m) }; if h.text() != t { h.set_text(&t) } let t = format!("{} de {}.", a.dia, &sis::MES[a.mes as usize - 1].chars().take(3).collect::<String>()); if dd.text() != t { dd.set_text(&t) } });
    let band = lado(0); d.pack_start(&band, false, false, 0); d.pack_start(&bico("img", "Wallpapers (Super+W)", "", |_| crate::galeria::vira()), false, false, 0); if g.width() > 1100 { let j = bot("Jogo", "btn", |_| casa::poe_jogo(!casa::jogo())); nome(&j, "Modo jogo: tira efeitos, widgets e avisos"); liga(&j, "on", casa::jogo()); d.pack_start(&j, false, false, 0) }
    let r = txt("", ""); r.set_margin_start(4); r.set_margin_end(4); let r2 = r.clone(); d.pack_start(&r, false, false, 0); tique(&r, 3000, false, move || { let t = format!("RAM {}", sis::gb(sis::ram().0)); if r2.text() != t { r2.set_text(&t) } });
    let p = classe(gtk::Button::new(), "btn"); nome(&p, "Painel rápido (Super+A)"); p.connect_clicked(|_| crate::painel::vira()); d.pack_start(&p, false, false, 0);
    c.pack_start(&e, false, false, 0); c.set_center_widget(Some(&hora)); c.pack_end(&d, false, false, 0); w.add(&c); let alt = ((ALT + mesa::VAO) * esc) as u32; let cima = v.barra == "cima"; let (tot, x0, x1) = (altura_total(), (g.x() * esc) as u32, ((g.x() + g.width()) * esc) as u32 - 1); let sobra = if cima { (g.y() * esc) as u32 + alt } else { tot.saturating_sub(((g.y() + g.height()) * esc) as u32) + alt };
    w.connect_realize(move |w| if let Some(x) = w.window().and_then(|w| w.downcast::<gdkx11::X11Window>().ok()) { gdk::Display::default().unwrap().sync(); x::reserva(x.xid() as u32, cima, sobra, x0, x1) });
    let eu = Rc::new(Barra { win: w.clone(), areas, jan, bot: p, band: band.clone() }); B.with(|b| *b.borrow_mut() = Some(eu)); VISTO.with(|v| *v.borrow_mut() = Default::default()); w.show_all(); bandeja::poe(&band); janelas(); botao();
}
fn altura_total() -> u32 { let d = gdk::Display::default().unwrap(); (0..d.n_monitors()).filter_map(|i| d.monitor(i)).map(|m| ((m.geometry().y() + m.geometry().height()) * m.scale_factor()) as u32).max().unwrap_or(0) }

/// ícone de uma janela: procura o app dono dela, senão usa o que a janela mandou
fn icone(j: &x::Janela) -> gtk::Image {
    let k = j.classe.to_lowercase(); let a = ICO.with(|c| c.borrow_mut().entry(k.clone()).or_insert_with(|| { let todos = gtk::gio::AppInfo::all(); let sim = |a: &&gtk::gio::AppInfo| { let id = a.id().unwrap_or_default().to_lowercase(); let id = id.trim_end_matches(".desktop"); let wm = a.downcast_ref::<gtk::gio::DesktopAppInfo>().and_then(|d| d.startup_wm_class()).map(|s| s.to_lowercase()).unwrap_or_default(); id == k || wm == k || id.rsplit('.').next() == Some(&k) }; todos.iter().find(sim).and_then(|a| a.icon()) }).clone());
    if a.is_some() { return gimg(a.as_ref(), 26) } if let Some((w, h, d)) = x::icone(j.id) { let p = gtk::gdk_pixbuf::Pixbuf::from_bytes(&glib::Bytes::from_owned(d), gtk::gdk_pixbuf::Colorspace::Rgb, true, 8, w, h, w * 4); if let Some(p) = p.scale_simple(26, 26, gtk::gdk_pixbuf::InterpType::Bilinear) { return gtk::Image::from_pixbuf(Some(&p)) } } gimg(None, 26)
}
pub fn janelas() {
    let Some(b) = b() else { return }; let e = casa::est(); let a = VISTO.with(|v| v.replace(e.clone())); if a == e { return }
    if a.areas != e.areas || a.area != e.area || a.janelas.iter().map(|j| j.area).ne(e.janelas.iter().map(|j| j.area)) {
        if a.areas != e.areas { limpa(&b.areas); for i in 0..e.areas.min(10) { let x = bot(&(i + 1).to_string(), "area", move |_| x::vai_area(i)); nome(&x, &format!("Área {}", i + 1)); b.areas.pack_start(&x, false, false, 0) } b.areas.show_all() }
        for (i, c) in b.areas.children().iter().enumerate() { liga(c, "aqui", i as u32 == e.area); liga(c, "tem", e.janelas.iter().any(|j| j.area == i as u32)) }
    }
    let ve = |e: &x::Estado| -> Vec<x::Janela> { e.janelas.iter().filter(|j| j.area == e.area || j.area == u32::MAX).cloned().collect() }; let l = ve(&e);
    if ve(&a) != l { limpa(&b.jan); for j in &l { let x = classe(gtk::Button::new(), "app"); x.add(&icone(j)); nome(&x, &j.nome); liga(&x, "min", j.min); let id = j.id; x.connect_clicked(move |_| if casa::est().ativa == id { x::minimiza(id) } else { x::ativa(id) }); x.connect_button_press_event(move |_, ev| { match ev.button() { 2 => x::fecha(id), 3 => mesa::menu(vec![mesa::item("", "Mostrar", move || x::ativa(id)), mesa::item("", "Minimizar", move || x::minimiza(id)), mesa::item("x", "Fechar", move || x::fecha(id))]).popup_at_pointer(Some(ev)), _ => return Propagation::Proceed } Propagation::Stop }); b.jan.pack_start(&x, false, false, 0) } b.jan.show_all() }
    for (c, j) in b.jan.children().iter().zip(&l) { liga(c, "foco", j.id == e.ativa) }
}
/// ícones de rede, som e bateria no canto
pub fn botao() {
    let Some(b) = b() else { return }; let l = lado(9); let r = rede::agora(); l.pack_start(&ico(match r.tipo { "cabo" => "cabo", "wifi" => "wifi", _ => "swifi" }, 19), false, false, 0); let s = som::agora(); l.pack_start(&ico(som::icone(&s), 19), false, false, 0); if crate::avisos::novos() > 0 { l.pack_start(&txt(&crate::avisos::novos().to_string(), "forte"), false, false, 0) } if let Some((c, _)) = sis::bateria() { l.pack_start(&txt(&format!("{c}%"), ""), false, false, 0) }
    if let Some(c) = b.bot.child() { unsafe { c.destroy() } } b.bot.add(&l); b.bot.show_all(); nome(&b.bot, &format!("Painel rápido. {}, volume {}%", if r.nome.is_empty() { "Sem internet" } else { &r.nome }, s.vol));
}
pub fn acende(on: bool) { if let Some(b) = b() { liga(&b.bot, "on", on) } }
