//! O estado que todo mundo divide: o visual escolhido e as janelas abertas agora.
use crate::{conf::Visual, tema, x::Estado};
use gtk::prelude::*;
use std::{cell::{Cell, RefCell}, time::Duration};

thread_local! {
    static V: RefCell<Visual> = RefCell::new(Visual::default()); static CSS: gtk::CssProvider = gtk::CssProvider::new(); static PEND: Cell<u32> = const { Cell::new(0) };
    static EST: RefCell<Estado> = RefCell::new(Estado::default()); static JOGO: Cell<bool> = const { Cell::new(false) };
}
pub fn v() -> Visual { V.with(|v| v.borrow().clone()) }
pub fn est() -> Estado { EST.with(|e| e.borrow().clone()) }
pub fn poe_est(e: Estado) { EST.with(|x| *x.borrow_mut() = e) }
pub fn jogo() -> bool { JOGO.with(|j| j.get()) }
/// modo jogo: sem efeitos, sem widgets e sem aviso na frente
pub fn poe_jogo(on: bool) { JOGO.with(|j| j.set(on)); crate::ui::roda(if on { "lite-efeitos desliga" } else { "lite-efeitos liga" }); crate::mesa::mostra_widgets(!on); crate::barra::refaz(); }

pub fn comeca() {
    V.with(|v| *v.borrow_mut() = Visual::le());
    if let Some(s) = gtk::gdk::Screen::default() { CSS.with(|c| gtk::StyleContext::add_provider_for_screen(&s, c, gtk::STYLE_PROVIDER_PRIORITY_USER)); s.connect_composited_changed(|_| pinta()); } pinta();
}
/// outra janela mudou o visual: lê de novo
pub fn rele() { let n = Visual::le(); if n != v() { V.with(|v| *v.borrow_mut() = n); pinta() } }
pub fn pinta() { let comp = gtk::gdk::Screen::default().is_some_and(|s| s.is_composited()); let c = tema::css_lite(&v(), comp); CSS.with(|p| if let Err(e) = p.load_from_data(c.as_bytes()) { eprintln!("css: {e}") }) }
/// muda o visual: grava, pinta a mesa na hora e o resto do sistema um tiquinho depois
pub fn muda(f: impl FnOnce(&mut Visual)) { let a = v(); V.with(|v| f(&mut v.borrow_mut())); let n = v(); if a == n { return } n.grava(); aplica(&a, &n) }
pub fn aplica(a: &Visual, n: &Visual) {
    pinta(); crate::mesa::mudou(a, n); if a.barra != n.barra || a.segundos != n.segundos || a.fonte != n.fonte || a.tam_fonte != n.tam_fonte || a.estilo != n.estilo { crate::barra::refaz() }
    let igual = { let mut b = a.clone(); b.papel = n.papel.clone(); b.widgets = n.widgets.clone(); b.troca = n.troca; b.barra = n.barra.clone(); b.segundos = n.segundos; b.tw = n.tw; b.segue = n.segue; b == *n }; if igual { return }
    PEND.with(|p| p.set(p.get() + 1)); let eu = PEND.with(|p| p.get()); gtk::glib::timeout_add_local_once(Duration::from_millis(350), move || if PEND.with(|p| p.get()) == eu { let v = v(); std::thread::spawn(move || tema::aplica(&v)); });
}
