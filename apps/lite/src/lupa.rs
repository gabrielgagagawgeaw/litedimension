//! Lupa: uma janela no canto mostra o que está perto do mouse, aumentado.
use crate::ui::*;
use gtk::{gdk, glib, prelude::*};
use std::cell::RefCell;
thread_local! { static L: RefCell<Option<gtk::Window>> = const { RefCell::new(None) }; }
const W: i32 = 460; const H: i32 = 260; const K: i32 = 2;
pub fn ligada() -> bool { L.with(|l| l.borrow().is_some()) }
pub fn liga(on: bool) {
    if let Some(w) = L.with(|l| l.borrow_mut().take()) { unsafe { w.destroy() } } if !on { return } let w = gtk::Window::new(gtk::WindowType::Popup); w.set_type_hint(gdk::WindowTypeHint::Notification); w.set_title("Lupa"); let c = classe(pilha(0), "lite aviso"); let i = gtk::Image::new(); i.set_size_request(W, H); c.add(&i); w.add(&c); w.show_all(); L.with(|l| *l.borrow_mut() = Some(w.clone()));
    let q = w.downgrade(); let ult = std::cell::Cell::new((-1, -1)); glib::timeout_add_local(std::time::Duration::from_millis(50), move || { let Some(w) = q.upgrade() else { return glib::ControlFlow::Break }; let Some(m) = gdk::Display::default().and_then(|d| d.default_seat()).and_then(|s| s.pointer()) else { return glib::ControlFlow::Continue }; let (_, x, y) = m.position(); ult.set((x, y)); let g = crate::mesa::principal().0; let r = gdk::Window::default_root_window(); let (l, a) = (W / K, H / K); let (x0, y0) = ((x - l / 2).clamp(0, (r.width() - l).max(0)), (y - a / 2).clamp(0, (r.height() - a).max(0)));
        // fica no lado contrário do mouse, pra não aumentar ela mesma
        w.move_(if x < g.x() + g.width() / 2 { g.x() + g.width() - W - 40 } else { g.x() + 14 }, g.y() + g.height() - H - 50); if let Some(p) = r.pixbuf(x0, y0, l, a).and_then(|p| p.scale_simple(W, H, gtk::gdk_pixbuf::InterpType::Bilinear)) { i.set_from_pixbuf(Some(&p)) } glib::ControlFlow::Continue });
}
