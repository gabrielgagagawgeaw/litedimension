//! A janela do fundo: wallpaper, a troca animada e os widgets que dá pra arrastar.
use crate::{casa, conf::{Visual, Widget}, papel::{self, Troca}, ui::*, widgets};
use gtk::{cairo::ImageSurface, gdk, glib::{self, Propagation}, prelude::*};
use std::{cell::{Cell, RefCell}, rc::Rc};

struct Tela { win: gtk::Window, area: gtk::DrawingArea, fixo: gtk::Fixed, papel: RefCell<ImageSurface>, troca: RefCell<Option<(Troca, i64)>>, geo: gdk::Rectangle, esc: i32, prin: bool, cartas: RefCell<Vec<(usize, gtk::EventBox)>> }
thread_local! { static T: RefCell<Vec<Rc<Tela>>> = const { RefCell::new(Vec::new()) }; static TOQUE: Cell<(f64, f64)> = const { Cell::new((-1., -1.)) }; static VISTA: Cell<bool> = const { Cell::new(true) }; static SORTE: Cell<i32> = const { Cell::new(2) }; static LIGADO: Cell<bool> = const { Cell::new(false) }; }
pub const LARG: i32 = 330; pub const VAO: i32 = 10; const PRESO: i32 = -1;
/// os widgets que se mexem param quando tem uma janela tampando tudo
pub fn vista() -> bool { VISTA.with(|v| v.get()) }
pub fn olha() { let e = casa::est(); VISTA.with(|v| v.set(!e.janelas.iter().any(|j| j.area == e.area && !j.min && (j.cheia || j.maxi)))) }
/// monitor principal (ou o primeiro, se ninguém escolheu)
pub fn principal() -> (gdk::Rectangle, i32) { let d = gdk::Display::default().unwrap(); let m = d.primary_monitor().or_else(|| d.monitor(0)).unwrap(); (m.geometry(), m.scale_factor()) }

pub fn abre() {
    monta(); if LIGADO.with(|l| l.replace(true)) { return } let n = Rc::new(Cell::new(0));
    // ligou, desligou ou mudou a resolução de um monitor: refaz tudo depois que parar de mexer
    if let Some(s) = gdk::Screen::default() { let f = move || { n.set(n.get() + 1); let (eu, n) = (n.get(), n.clone()); glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || if n.get() == eu { monta(); crate::barra::abre() }); }; let g = f.clone(); s.connect_monitors_changed(move |_| f()); s.connect_size_changed(move |_| g()); }
}
fn monta() {
    T.with(|t| for x in t.borrow_mut().drain(..) { unsafe { x.win.destroy() } }); let d = gdk::Display::default().unwrap(); let (p, _) = principal(); let v = casa::v(); let mut novas = vec![]; let mut foi = false;
    for i in 0..d.n_monitors() { let Some(m) = d.monitor(i) else { continue }; let g = m.geometry(); let prin = !foi && g == p; foi |= prin; if novas.iter().any(|t: &Rc<Tela>| t.geo == g) { continue } novas.push(uma(&v, g, m.scale_factor(), prin)) }
    T.with(|t| *t.borrow_mut() = novas); poe_widgets();
}
fn uma(v: &Visual, geo: gdk::Rectangle, esc: i32, prin: bool) -> Rc<Tela> {
    let win = gtk::Window::new(gtk::WindowType::Toplevel); win.set_type_hint(gdk::WindowTypeHint::Desktop); win.set_title("Mesa"); win.set_decorated(false); win.set_skip_taskbar_hint(true); win.set_skip_pager_hint(true); win.set_resizable(false); win.set_accept_focus(false); win.set_app_paintable(true); win.stick(); win.set_size_request(geo.width(), geo.height()); win.move_(geo.x(), geo.y());
    let (area, fixo, cima) = (gtk::DrawingArea::new(), gtk::Fixed::new(), gtk::Overlay::new()); area.set_size_request(geo.width(), geo.height()); cima.add(&area); cima.add_overlay(&fixo); cima.set_overlay_pass_through(&fixo, true); win.add(&cima);
    let t = Rc::new(Tela { win, area, fixo, papel: RefCell::new(papel::faz(v, geo.width() * esc, geo.height() * esc)), troca: RefCell::new(None), geo, esc, prin, cartas: Default::default() });
    let q = Rc::downgrade(&t); t.area.connect_draw(move |_, c| { let Some(t) = q.upgrade() else { return Propagation::Proceed }; let k = 1. / t.esc as f64; c.scale(k, k); let novo = t.papel.borrow(); if let Some((tr, i)) = &*t.troca.borrow() { let p = (glib::monotonic_time() - i) as f64 / 1000. / tr.dura(); if p < 1. { tr.desenha(c, &novo, p.max(0.)); return Propagation::Proceed } } let _ = c.set_source_surface(&*novo, 0., 0.); let _ = c.paint(); Propagation::Proceed });
    t.win.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::SCROLL_MASK); t.win.connect_button_press_event(|_, e| { TOQUE.with(|t| t.set(e.position())); if e.button() == 3 { menu_mesa(e) } Propagation::Proceed });
    t.win.show_all(); t.win.window().inspect(|w| w.lower()); t
}
/// chama quando o visual muda: só refaz o que mudou
pub fn mudou(a: &Visual, n: &Visual) {
    let cor = a.bg != n.bg || a.acc != n.acc || a.estilo != n.estilo; if a.papel != n.papel || (cor && papel::eh_ponto(&n.papel)) { troca_papel(n, a.papel != n.papel) }
    if a.widgets != n.widgets || a.barra != n.barra || a.estilo != n.estilo || a.fonte != n.fonte || a.tam_fonte != n.tam_fonte { poe_widgets() } else if cor { T.with(|t| for x in t.borrow().iter() { x.fixo.queue_draw() }) }
}
fn troca_papel(v: &Visual, anima: bool) {
    let mut n = v.troca; if n == 11 { n = SORTE.with(|s| { s.set(2 + (s.get() - 2 + 1 + (glib::monotonic_time() % 7) as i32) % 9); s.get() }) } let anima = anima && n > 1 && v.animacoes && !casa::jogo();
    for t in T.with(|t| t.borrow().clone()) {
        let nova = papel::faz(v, t.geo.width() * t.esc, t.geo.height() * t.esc); let velho = t.papel.replace(nova); if !anima { t.troca.replace(None); t.area.queue_draw(); continue }
        let (w, h) = (velho.width() as f64, velho.height() as f64); let (x, y) = TOQUE.with(|p| p.get()); let (x, y) = if x < 0. { (w / 2., h / 2.) } else { (x * t.esc as f64, y * t.esc as f64) }; let tr = Troca::nova(n, velho, x, y, v.tinta().acc); let dura = tr.dura(); let i = glib::monotonic_time(); t.troca.replace(Some((tr, i)));
        let q = Rc::downgrade(&t); t.area.add_tick_callback(move |a, _| { a.queue_draw(); let Some(t) = q.upgrade() else { return glib::ControlFlow::Break }; if t.troca.borrow().as_ref().map_or(true, |x| x.1 != i) { return glib::ControlFlow::Break } if (glib::monotonic_time() - i) as f64 / 1000. > dura { t.troca.replace(None); return glib::ControlFlow::Break } glib::ControlFlow::Continue });
    }
}
pub fn redesenha() { T.with(|t| for x in t.borrow().iter() { x.win.queue_draw() }); }
pub fn testa_troca() { let v = casa::v(); troca_papel(&v, true) }
fn prin() -> Option<Rc<Tela>> { T.with(|t| t.borrow().iter().find(|t| t.prin).or(t.borrow().first()).cloned()) }
pub fn mostra_widgets(on: bool) { if let Some(t) = prin() { t.fixo.set_visible(on) } }

pub fn poe_widgets() {
    let Some(t) = prin() else { return }; limpa(&t.fixo); t.cartas.borrow_mut().clear(); let v = casa::v();
    for (i, w) in v.widgets.iter().enumerate() {
        let Some(corpo) = widgets::cria(w) else { continue }; let e = gtk::EventBox::new(); let c = classe(pilha(0), "lite card"); if widgets::limpo(&w.tipo) { classe(c.clone(), "limpa"); } c.set_size_request(widgets::largura(&w.tipo), -1); c.pack_start(&corpo, true, true, 0); e.add(&c); e.set_visible_window(false); e.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::POINTER_MOTION_MASK);
        arrasta(&t, &e, &c, i, w.clone()); t.fixo.put(&e, 0, 0); t.cartas.borrow_mut().push((i, e));
    }
    if t.win.is_visible() { t.fixo.show_all() } if casa::jogo() { t.fixo.hide() } arruma(&t); let q = Rc::downgrade(&t); glib::idle_add_local_once(move || if let Some(t) = q.upgrade() { arruma(&t) });
}
/// empilha os que estão em coluna e respeita quem foi arrastado
fn arruma(t: &Rc<Tela>) {
    let v = casa::v(); let topo = if v.barra == "cima" { VAO + crate::barra::ALT + VAO } else { VAO }; let (mut e, mut d) = (topo, topo); let (w, h) = (t.geo.width(), t.geo.height()); let fim = if v.barra == "cima" { h - VAO } else { h - VAO - crate::barra::ALT - VAO };
    // na coluna, x = -1 quer dizer "fica nesta altura": é como ficam os outros quando um deles sai arrastado
    let (cs, mut ocup, mut presos) = (t.cartas.borrow(), Vec::<(i32, i32, i32, i32)>::new(), Vec::new()); let bate = |o: &[(i32, i32, i32, i32)], x: i32, y: i32, l: i32, a: i32| o.iter().find(|r| x < r.0 + r.2 && r.0 < x + l && y < r.1 + r.3 && r.1 < y + a).map(|r| r.1 + r.3 + VAO); let mut ordem: Vec<_> = cs.iter().filter_map(|(i, c)| Some((v.widgets.get(*i)?, c))).collect(); ordem.sort_by_key(|(x, _)| if x.col.is_empty() { (0, 0) } else if x.x == PRESO { (1, x.y) } else { (2, 0) });
    for (x, c) in ordem { let (_, n) = c.preferred_size(); let lado = if x.col == "d" { w - VAO - n.width } else { VAO }; let (px, py) = if x.col.is_empty() { (x.x.clamp(0, (w - 60).max(0)), x.y.clamp(0, (h - 60).max(0))) } else if x.x == PRESO { let mut y = x.y.max(topo); if let Some(b) = bate(&presos, lado, y, n.width, n.height) { y = b } presos.push((lado, y, n.width, n.height)); (lado, y) } else { let y = if x.col == "d" { &mut d } else { &mut e }; while let Some(b) = bate(&ocup, lado, *y, n.width, n.height) { *y = b } (lado, *y) }; ocup.push((px, py, n.width, n.height)); c.set_visible(x.col.is_empty() || py + n.height <= fim + 40 || py == topo); t.fixo.move_(c, px, py) }
}
fn arrasta(t: &Rc<Tela>, e: &gtk::EventBox, c: &gtk::Box, i: usize, w: Widget) {
    let ini: Rc<Cell<Option<(f64, f64, i32, i32, bool)>>> = Rc::new(Cell::new(None)); let (a, b, d) = (ini.clone(), ini.clone(), ini); let q = Rc::downgrade(t);
    e.connect_button_press_event(move |e, ev| { if ev.button() == 3 { menu_widget(ev, i, &w); return Propagation::Stop } if ev.button() == 1 { let al = e.allocation(); a.set(Some((ev.root().0, ev.root().1, al.x(), al.y(), false))) } Propagation::Stop });
    let cc = c.clone(); let q2 = q.clone(); e.connect_motion_notify_event(move |e, ev| { if let Some((x, y, ox, oy, foi)) = b.get() { let (dx, dy) = (ev.root().0 - x, ev.root().1 - y); if !foi && dx.hypot(dy) < 8. { return Propagation::Stop } if !foi { liga(&cc, "arrasta", true); b.set(Some((x, y, ox, oy, true))) } if let Some(t) = q2.upgrade() { t.fixo.move_(e, (ox + dx as i32).max(0), (oy + dy as i32).max(0)) } } Propagation::Stop });
    let cc = c.clone(); e.connect_button_release_event(move |_, ev| { if let Some((x, y, ox, oy, true)) = d.take() { liga(&cc, "arrasta", false); let g = |v: i32| (v as f64 / 10.).round() as i32 * 10; let (nx, ny) = (g(ox + (ev.root().0 - x) as i32), g(oy + (ev.root().1 - y) as i32)); let onde: Vec<(usize, i32)> = q.upgrade().map(|t| t.cartas.borrow().iter().map(|(i, c)| (*i, c.allocation().y())).collect()).unwrap_or_default(); glib::idle_add_local_once(move || casa::muda(|v| { for (j, y) in onde { if let Some(w) = v.widgets.get_mut(j).filter(|w| j != i && !w.col.is_empty()) { w.x = PRESO; w.y = y } } if let Some(w) = v.widgets.get_mut(i) { w.col.clear(); w.x = nx.max(0); w.y = ny.max(0) } })); } Propagation::Stop });
}
pub fn item(i: &str, t: &str, f: impl Fn() + 'static) -> gtk::MenuItem { let m = gtk::MenuItem::new(); let l = lado(12); if !i.is_empty() { l.pack_start(&ico(i, 19), false, false, 0) } l.pack_start(&txt(t, ""), true, true, 0); m.add(&l); m.connect_activate(move |_| f()); m }
pub fn menu(l: Vec<gtk::MenuItem>) -> gtk::Menu { let m = classe(gtk::Menu::new(), "lite"); for i in l { m.append(&i) } m.show_all(); m }
fn menu_mesa(e: &gdk::EventButton) {
    let m = menu(vec![item("vis", "Aparência", || crate::aparencia::abre("")), item("tela", "Configurações de exibição", || roda("xfce4-display-settings"))]); m.append(&gtk::SeparatorMenuItem::new()); m.append(&item("wid", "Widgets", || crate::aparencia::abre("widgets"))); m.append(&item("img", "Trocar wallpaper", crate::galeria::vira)); m.append(&item("term", "Terminal", || roda("exo-open --launch TerminalEmulator"))); m.show_all(); m.popup_at_pointer(Some(e));
}
fn menu_widget(e: &gdk::EventButton, i: usize, w: &Widget) {
    let mut l = vec![]; for (c, n) in [("e", "Coluna da esquerda"), ("d", "Coluna da direita")] { if w.col != c { l.push(item("wid", n, move || casa::muda(|v| if let Some(w) = v.widgets.get_mut(i) { w.col = c.into(); w.x = 0 }))) } } l.push(item("mais", "Mais widgets", || crate::aparencia::abre("widgets"))); l.push(item("x", "Tirar da mesa", move || casa::muda(|v| if i < v.widgets.len() { v.widgets.remove(i); }))); menu(l).popup_at_pointer(Some(e));
}
