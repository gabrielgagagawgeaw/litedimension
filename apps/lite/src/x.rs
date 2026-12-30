//! Conversa com o servidor gráfico: janelas abertas, áreas de trabalho e espaço reservado da barra.
use gtk::glib;
use std::sync::mpsc;
use x11rb::{connection::Connection, protocol::{xproto::*, Event}, rust_connection::RustConnection, wrapper::ConnectionExt as _};

x11rb::atom_manager! { pub Atomos: AtomosCookie {
    _NET_CLIENT_LIST, _NET_ACTIVE_WINDOW, _NET_CURRENT_DESKTOP, _NET_NUMBER_OF_DESKTOPS, _NET_WM_DESKTOP, _NET_WM_STATE, _NET_WM_STATE_HIDDEN, _NET_WM_STATE_SKIP_TASKBAR,
    _NET_WM_STATE_FULLSCREEN, _NET_WM_STATE_MAXIMIZED_VERT, _NET_WM_STATE_MAXIMIZED_HORZ, _NET_WM_NAME, UTF8_STRING, _NET_WM_WINDOW_TYPE, _NET_WM_WINDOW_TYPE_DOCK, _NET_WM_WINDOW_TYPE_DESKTOP, _NET_CLOSE_WINDOW,
    _NET_WM_STRUT_PARTIAL, _NET_WM_STRUT, WM_CHANGE_STATE, _NET_WM_ICON,
} }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Janela { pub id: u32, pub area: u32, pub classe: String, pub nome: String, pub min: bool, pub cheia: bool, pub maxi: bool }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Estado { pub areas: u32, pub area: u32, pub ativa: u32, pub janelas: Vec<Janela> }

fn um(c: &RustConnection, w: u32, a: u32, t: AtomEnum) -> Option<u32> { c.get_property(false, w, a, t, 0, 1).ok()?.reply().ok()?.value32()?.next() }
fn varios(c: &RustConnection, w: u32, a: u32, t: AtomEnum) -> Vec<u32> { c.get_property(false, w, a, t, 0, 4096).ok().and_then(|r| r.reply().ok()).and_then(|r| r.value32().map(|v| v.collect())).unwrap_or_default() }

fn olha(c: &RustConnection, raiz: u32, a: &Atomos) -> Estado {
    let mut e = Estado { areas: um(c, raiz, a._NET_NUMBER_OF_DESKTOPS, AtomEnum::CARDINAL).unwrap_or(1), area: um(c, raiz, a._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL).unwrap_or(0), ativa: um(c, raiz, a._NET_ACTIVE_WINDOW, AtomEnum::WINDOW).unwrap_or(0), janelas: vec![] };
    for id in varios(c, raiz, a._NET_CLIENT_LIST, AtomEnum::WINDOW) {
        let tipo = varios(c, id, a._NET_WM_WINDOW_TYPE, AtomEnum::ATOM); if tipo.contains(&a._NET_WM_WINDOW_TYPE_DOCK) || tipo.contains(&a._NET_WM_WINDOW_TYPE_DESKTOP) { continue }
        let est = varios(c, id, a._NET_WM_STATE, AtomEnum::ATOM); if est.contains(&a._NET_WM_STATE_SKIP_TASKBAR) { continue }
        let classe = c.get_property(false, id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256).ok().and_then(|r| r.reply().ok()).map(|r| String::from_utf8_lossy(&r.value).split('\0').nth(1).unwrap_or("").to_string()).unwrap_or_default();
        let nome = c.get_property(false, id, a._NET_WM_NAME, a.UTF8_STRING, 0, 256).ok().and_then(|r| r.reply().ok()).map(|r| String::from_utf8_lossy(&r.value).to_string()).unwrap_or_default();
        let _ = c.change_window_attributes(id, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE));
        e.janelas.push(Janela { id, area: um(c, id, a._NET_WM_DESKTOP, AtomEnum::CARDINAL).unwrap_or(0), classe, nome, min: est.contains(&a._NET_WM_STATE_HIDDEN), cheia: est.contains(&a._NET_WM_STATE_FULLSCREEN), maxi: est.contains(&a._NET_WM_STATE_MAXIMIZED_VERT) });
    }
    e
}
/// fica de olho nas janelas noutra linha de execução e avisa a mesa quando algo muda
pub fn vigia(f: impl Fn(Estado) + 'static) {
    let (tx, rx) = mpsc::channel::<Estado>(); let ctx = glib::MainContext::default();
    let guarda = std::rc::Rc::new(f); let rx = std::rc::Rc::new(rx);
    thread_local! { static CHEGOU: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) }; }
    CHEGOU.with(|c| *c.borrow_mut() = Some(Box::new(move || { if let Some(e) = rx.try_iter().last() { guarda(e) } })));
    std::thread::spawn(move || {
        let Ok((c, n)) = x11rb::connect(None) else { return }; let raiz = c.setup().roots[n].root; let Ok(a) = Atomos::new(&c).and_then(|k| Ok(k.reply())) else { return }; let Ok(a) = a else { return };
        let _ = c.change_window_attributes(raiz, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE)); let _ = c.flush(); let mut antes = Estado::default();
        loop {
            let e = olha(&c, raiz, &a);
            if e != antes { antes = e.clone(); if tx.send(e).is_err() { return } ctx.invoke(|| CHEGOU.with(|c| if let Some(f) = &*c.borrow() { f() })); }
            // espera algo que interessa; janela que muda o título toda hora não acorda à toa
            loop { match c.wait_for_event() { Ok(Event::PropertyNotify(p)) => { let x = p.atom; if x == a._NET_CLIENT_LIST || x == a._NET_ACTIVE_WINDOW || x == a._NET_CURRENT_DESKTOP || x == a._NET_NUMBER_OF_DESKTOPS || x == a._NET_WM_STATE || x == a._NET_WM_DESKTOP || x == a._NET_WM_NAME { break } } Ok(_) => {} Err(_) => return } }
            std::thread::sleep(std::time::Duration::from_millis(15)); while let Ok(Some(_)) = c.poll_for_event() {}
        }
    });
}
fn pede(f: impl FnOnce(&RustConnection, u32, &Atomos)) { if let Ok((c, n)) = x11rb::connect(None) { let raiz = c.setup().roots[n].root; if let Ok(Ok(a)) = Atomos::new(&c).map(|k| k.reply()) { f(&c, raiz, &a); let _ = c.sync(); } } }
fn recado(c: &RustConnection, raiz: u32, w: u32, tipo: u32, d: [u32; 5]) { let _ = c.send_event(false, raiz, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ClientMessageEvent::new(32, w, tipo, d)); }
pub fn vai_area(i: u32) { pede(|c, r, a| recado(c, r, r, a._NET_CURRENT_DESKTOP, [i, 0, 0, 0, 0])) }
pub fn ativa(w: u32) { pede(|c, r, a| recado(c, r, w, a._NET_ACTIVE_WINDOW, [2, 0, 0, 0, 0])) }
pub fn minimiza(w: u32) { pede(|c, r, a| recado(c, r, w, a.WM_CHANGE_STATE, [3, 0, 0, 0, 0])) }
pub fn fecha(w: u32) { pede(|c, r, a| recado(c, r, w, a._NET_CLOSE_WINDOW, [0, 2, 0, 0, 0])) }
/// mexe na janela que está na frente: o gerenciador de janelas só aceita um atalho pra cada coisa, então o segundo passa por aqui
pub fn da_frente(o: &str) { pede(|c, r, a| { let Some(w) = um(c, r, a._NET_ACTIVE_WINDOW, AtomEnum::WINDOW).filter(|w| *w != 0) else { return }; if varios(c, w, a._NET_WM_WINDOW_TYPE, AtomEnum::ATOM).contains(&a._NET_WM_WINDOW_TYPE_DESKTOP) { return } match o { "fecha" => recado(c, r, w, a._NET_CLOSE_WINDOW, [0, 2, 0, 0, 0]), _ => recado(c, r, w, a._NET_WM_STATE, [2, a._NET_WM_STATE_MAXIMIZED_VERT, a._NET_WM_STATE_MAXIMIZED_HORZ, 2, 0]) } }) }
/// reserva o espaço da barra pra janela maximizada não passar por baixo
pub fn reserva(w: u32, cima: bool, alt: u32, x0: u32, x1: u32) {
    pede(|c, _, a| { let v = if cima { [0, 0, alt, 0, 0, 0, 0, 0, x0, x1, 0, 0] } else { [0, 0, 0, alt, 0, 0, 0, 0, 0, 0, x0, x1] };
        let _ = c.change_property32(PropMode::REPLACE, w, a._NET_WM_STRUT_PARTIAL, AtomEnum::CARDINAL, &v); let _ = c.change_property32(PropMode::REPLACE, w, a._NET_WM_STRUT, AtomEnum::CARDINAL, &v[..4]); })
}
/// ícone que o próprio programa manda, pra quando ele não está no tema
pub fn icone(w: u32) -> Option<(i32, i32, Vec<u8>)> {
    let mut r = None; pede(|c, _, a| { let v = c.get_property(false, w, a._NET_WM_ICON, AtomEnum::CARDINAL, 0, 300_000).ok().and_then(|r| r.reply().ok()).and_then(|r| r.value32().map(|v| v.collect::<Vec<_>>())).unwrap_or_default();
        let (mut i, mut m): (usize, Option<(usize, u32, u32)>) = (0, None); while i + 2 < v.len() { let (l, h) = (v[i], v[i + 1]); let n = (l as usize).saturating_mul(h as usize); if n == 0 || i + 2 + n > v.len() { break } if m.map_or(true, |(_, x, _)| (l >= 48 && (x < 48 || l < x)) || (x < 48 && l > x)) { m = Some((i + 2, l, h)) } i += 2 + n }
        if let Some((o, l, h)) = m { r = Some((l as i32, h as i32, v[o..o + (l * h) as usize].iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]).collect())) } }); r
}
/// avisa quando a tecla Super foi apertada e solta sem mais nada junto
pub fn super_sozinho(f: impl Fn() + 'static) {
    use x11rb::protocol::xinput::{self, ConnectionExt as _}; thread_local! { static F: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) }; } F.with(|c| *c.borrow_mut() = Some(Box::new(f))); let ctx = glib::MainContext::default();
    std::thread::spawn(move || {
        let Ok((c, n)) = x11rb::connect(None) else { return }; let raiz = c.setup().roots[n].root; let _ = c.xinput_xi_query_version(2, 2).map(|k| k.reply());
        let m = xinput::XIEventMask::RAW_KEY_PRESS | xinput::XIEventMask::RAW_KEY_RELEASE | xinput::XIEventMask::RAW_BUTTON_PRESS; let _ = c.xinput_xi_select_events(raiz, &[xinput::EventMask { deviceid: 1, mask: vec![m] }]); let _ = c.flush();
        let (k0, k1) = (c.setup().min_keycode, c.setup().max_keycode); let Some(mapa) = c.get_keyboard_mapping(k0, k1 - k0 + 1).ok().and_then(|r| r.reply().ok()) else { return }; let por = mapa.keysyms_per_keycode as usize; let sup: Vec<u32> = mapa.keysyms.chunks(por).enumerate().filter(|(_, k)| k.contains(&0xffeb) || k.contains(&0xffec)).map(|(i, _)| i as u32 + k0 as u32).collect(); let mut so = false;
        while let Ok(e) = c.wait_for_event() { match e { Event::XinputRawKeyPress(e) => so = sup.contains(&e.detail), Event::XinputRawButtonPress(_) => so = false, Event::XinputRawKeyRelease(e) if sup.contains(&e.detail) => { if so { ctx.invoke(|| F.with(|f| if let Some(f) = &*f.borrow() { f() })) } so = false } _ => {} } }
    });
}
