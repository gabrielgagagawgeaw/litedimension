//! Peças pequenas que todas as telas usam: ícones de traço, botões, linhas.
use gtk::{cairo::Context, prelude::*};
use std::f64::consts::PI;

pub const TRACO: &[(&str, &str)] = &[
    ("wifi", "M2 9a15 15 0 0 1 20 0M5.5 13a10 10 0 0 1 13 0M9 16.8a5 5 0 0 1 6 0M12 20h.01"), ("swifi", "M2 9a15 15 0 0 1 5-3.3M12 5c3.8 0 7.3 1.5 10 4M5.5 13a10 10 0 0 1 4-2.5M15 11a10 10 0 0 1 3.5 2M9 16.8a5 5 0 0 1 6 0M12 20h.01M3 3l18 18"),
    ("cabo", "M9 3h6v5h-6zM12 8v5M4 13h16M6 13v4M18 13v4M4 17h4v4H4zM16 17h4v4h-4z"), ("bt", "M7 7l10 10-5 4V3l5 4L7 17"),
    ("aviao", "M12 2.5c1 0 1.5 1 1.5 2.5v4l7.5 4.5v2L13.5 13v4.5l2.5 2V21l-4-1-4 1v-1.5l2.500-2V13L3 15.5v-2L10.5 9V5c0-1.5.5-2.5 1.5-2.5z"), ("np", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M8 12h8"),
    ("noite", "M19 14A8 8 0 1 1 10 5a6.5 6.5 0 0 0 9 9z"), ("jogo", "M7 8h10a4 4 0 0 1 4 4v2a3 3 0 0 1-5.5 1.5h-7A3 3 0 0 1 3 14v-2a4 4 0 0 1 4-4M8 10v4M6 12h4M16 11h.01M17.5 13h.01"),
    ("vol0", "M4 9v6h4l5 4V5L8 9zM17 9.5l5 5M22 9.5l-5 5"), ("vol1", "M4 9v6h4l5 4V5L8 9zM17 9a4 4 0 0 1 0 6"), ("vol2", "M4 9v6h4l5 4V5L8 9zM16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11"),
    ("mic", "M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3M6 11a6 6 0 0 0 12 0M12 17v4M9 21h6"), ("bri", "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5L19 19M5 19l1.5-1.5M17.5 6.5L19 5"),
    ("print", "M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M9 9h6v6H9z"), ("conf", "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4"),
    ("trava", "M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3"), ("cad", "M7 11h10v8H7zM9 11V8.5a3 3 0 0 1 6 0V11"), ("liga", "M12 3v8M6.5 6.5a8 8 0 1 0 11 0"), ("seta", "M9 5l7 7-7 7"), ("volta", "M15 5l-7 7 7 7"), ("ok", "M4 12l5 5L20 6"),
    ("img", "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15.5 9h.01"), ("vis", "M12 3a9 9 0 1 0 0 18c1.5 0 2-1 2-2 0-1.6-1-2 0-3s2-1 3.5-1c2 0 3.5-1.5 3.5-3.5C21 6.5 17 3 12 3M7.5 12h.01M9.5 7.5h.01M14.5 7.5h.01"),
    ("tela", "M3 4h18v12H3zM12 16v4M8 20h8"), ("wid", "M4 4h7v9H4zM13 4h7v5h-7zM13 11h7v9h-7zM4 15h7v5H4z"), ("x", "M5 5l14 14M19 5L5 19"), ("mais", "M12 5v14M5 12h14"), ("lupa", "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13M15.5 15.5L20 20"),
    ("play", "M8 5l11 7-11 7z"), ("pausa", "M8 5v14M16 5v14"), ("ant", "M18 5L9 12l9 7zM6 5v14"), ("prox", "M6 5l9 7-9 7zM18 5v14"), ("reinicia", "M4 12a8 8 0 1 0 2.5-5.8M4 4v5h5"), ("dorme", "M19 14A8 8 0 1 1 10 5a6.5 6.5 0 0 0 9 9z"), ("sai", "M10 4H5v16h5M14 8l4 4-4 4M18 12H9"),
    ("bat", "M3 8h15v8H3zM21 11v2"), ("term", "M4 5h16v14H4zM7.5 9.5l3 2.5-3 2.5M12.500 15h4"), ("tecl", "M3 7h18v10H3zM6.5 10.5h.01M10 10.5h.01M14 10.5h.01M17.5 10.5h.01M8 14h8"), ("acess", "M12 3a2 2 0 1 0 0 4 2 2 0 0 0 0-4M4 9l8 1.500 8-1.500M12 10.5V15M12 15l-3.500 6M12 15l3.5 6"),
    ("mesas", "M3 5h13v10H3zM8 19h13V9"), ("aviso", "M12 4L2.5 20h19zM12 10v4M12 17h.01"), ("lixo", "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"), ("salva", "M12 4v11M7 10.5l5 5 5-5M4 20h16"), ("disco", "M4 6h16v12H4zM4 14h16M16.500 16h.01"),
];
/// os três "olhos e focinho" e as duas orelhas do Cubo, a logo
pub const CUBO: &[(&str, f64)] = &[("M50 38.44L77.96 52L50 65.56L22.04 52Z", 232.), ("M19.2 55.51L47.8 69.38L47.8 96.25L19.2 71.98Z", 150.), ("M80.8 55.51L52.2 69.38L52.2 96.25L80.8 71.98Z", 66.), ("M18.84 48.66L13.87 3.86L46.22 35.39Z", 196.), ("M81.16 48.66L86.13 3.86L53.78 35.39Z", 104.)];

/// lê um caminho de SVG e desenha no cairo
pub fn caminho(c: &Context, d: &str) {
    let b = d.as_bytes(); let mut i = 0; let mut cmd = b' '; let (mut x, mut y, mut x0, mut y0) = (0., 0., 0., 0.); let (mut cx, mut cy) = (0., 0.); let mut ant = b' ';
    fn pula(b: &[u8], i: &mut usize) { while *i < b.len() && (b[*i] == b' ' || b[*i] == b',' || b[*i] == b'\n') { *i += 1 } }
    fn num(b: &[u8], i: &mut usize) -> f64 { pula(b, i); let s = *i; if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') { *i += 1 } let mut p = false; while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !p)) { p |= b[*i] == b'.'; *i += 1 } std::str::from_utf8(&b[s..*i]).ok().and_then(|t| t.parse().ok()).unwrap_or(0.) }
    fn chave(b: &[u8], i: &mut usize) -> bool { pula(b, i); let v = *i < b.len() && b[*i] == b'1'; *i += 1; v }
    loop {
        pula(b, &mut i); if i >= b.len() { break } if b[i].is_ascii_alphabetic() { cmd = b[i]; i += 1 }
        let r = cmd.is_ascii_lowercase(); let (bx, by) = if r { (x, y) } else { (0., 0.) };
        match cmd.to_ascii_uppercase() {
            b'M' => { x = bx + num(b, &mut i); y = by + num(b, &mut i); (x0, y0) = (x, y); c.move_to(x, y); cmd = if r { b'l' } else { b'L' } }
            b'L' => { x = bx + num(b, &mut i); y = by + num(b, &mut i); c.line_to(x, y) } b'H' => { x = bx + num(b, &mut i); c.line_to(x, y) } b'V' => { y = by + num(b, &mut i); c.line_to(x, y) }
            b'C' | b'S' => { let (a1, a2) = if cmd.to_ascii_uppercase() == b'C' { (bx + num(b, &mut i), by + num(b, &mut i)) } else if ant == b'C' || ant == b'S' { (2. * x - cx, 2. * y - cy) } else { (x, y) }; cx = bx + num(b, &mut i); cy = by + num(b, &mut i); x = bx + num(b, &mut i); y = by + num(b, &mut i); c.curve_to(a1, a2, cx, cy, x, y) }
            b'Q' => { let (qx, qy) = (bx + num(b, &mut i), by + num(b, &mut i)); let (nx, ny) = (bx + num(b, &mut i), by + num(b, &mut i)); c.curve_to(x + 2. / 3. * (qx - x), y + 2. / 3. * (qy - y), nx + 2. / 3. * (qx - nx), ny + 2. / 3. * (qy - ny), nx, ny); (x, y) = (nx, ny) }
            b'A' => { let (mut rx, mut ry, fi) = (num(b, &mut i).abs(), num(b, &mut i).abs(), num(b, &mut i).to_radians()); let (la, sw) = (chave(b, &mut i), chave(b, &mut i)); let (nx, ny) = (bx + num(b, &mut i), by + num(b, &mut i));
                let (dx, dy) = ((x - nx) / 2., (y - ny) / 2.); let (px, py) = (fi.cos() * dx + fi.sin() * dy, -fi.sin() * dx + fi.cos() * dy); let l = px * px / rx / rx + py * py / ry / ry; if l > 1. { rx *= l.sqrt(); ry *= l.sqrt() }
                let q = ((rx * rx * ry * ry - rx * rx * py * py - ry * ry * px * px) / (rx * rx * py * py + ry * ry * px * px)).max(0.).sqrt() * if la == sw { -1. } else { 1. }; let (ex, ey) = (q * rx * py / ry, -q * ry * px / rx);
                let (mx, my) = (fi.cos() * ex - fi.sin() * ey + (x + nx) / 2., fi.sin() * ex + fi.cos() * ey + (y + ny) / 2.); let a = ((py - ey) / ry).atan2((px - ex) / rx); let z = ((-py - ey) / ry).atan2((-px - ex) / rx);
                let _ = c.save(); c.translate(mx, my); c.rotate(fi); c.scale(rx, ry); if sw { c.arc(0., 0., 1., a, z) } else { c.arc_negative(0., 0., 1., a, z) } let _ = c.restore(); (x, y) = (nx, ny) }
            b'Z' => { c.close_path(); (x, y) = (x0, y0) } _ => break,
        }
        ant = cmd.to_ascii_uppercase();
    }
}
/// ícone de traço que pega a cor do botão onde está
pub fn ico(nome: &str, tam: i32) -> gtk::DrawingArea {
    let a = gtk::DrawingArea::new(); a.set_size_request(tam, tam); a.set_valign(gtk::Align::Center); a.set_halign(gtk::Align::Center); let d = TRACO.iter().find(|x| x.0 == nome).map_or("", |x| x.1);
    a.connect_draw(move |a, c| { let f = a.style_context().color(a.state_flags()); c.set_source_rgba(f.red(), f.green(), f.blue(), f.alpha()); let k = tam as f64 / 24.; c.scale(k, k); caminho(c, d); c.set_line_width(1.9); c.set_line_cap(gtk::cairo::LineCap::Round); c.set_line_join(gtk::cairo::LineJoin::Round); let _ = c.stroke(); gtk::glib::Propagation::Proceed }); a
}
pub fn cubo(alt: i32) -> gtk::DrawingArea {
    let a = gtk::DrawingArea::new(); a.set_size_request(alt * 76 / 96, alt); a.set_valign(gtk::Align::Center);
    a.connect_draw(move |a, c| { let f = a.style_context().color(a.state_flags()); c.set_source_rgba(f.red(), f.green(), f.blue(), 1.); let k = alt as f64 / 96.; c.scale(k, k); c.translate(-12., -2.); for (p, _) in CUBO { caminho(c, p) } let _ = c.fill(); gtk::glib::Propagation::Proceed }); a
}
pub fn redondo(c: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) { let r = r.min(w / 2.).min(h / 2.); c.new_sub_path(); c.arc(x + w - r, y + r, r, -PI / 2., 0.); c.arc(x + w - r, y + h - r, r, 0., PI / 2.); c.arc(x + r, y + h - r, r, PI / 2., PI); c.arc(x + r, y + r, r, PI, 1.5 * PI); c.close_path() }

pub fn classe<W: IsA<gtk::Widget>>(w: W, c: &str) -> W { for k in c.split(' ').filter(|k| !k.is_empty()) { w.style_context().add_class(k) } w }
pub fn liga<W: IsA<gtk::Widget>>(w: &W, c: &str, on: bool) { if on { w.style_context().add_class(c) } else { w.style_context().remove_class(c) } }
pub fn txt(t: &str, c: &str) -> gtk::Label { let l = gtk::Label::new(Some(t)); l.set_xalign(0.); classe(l, c) }
/// texto que quebra linha
pub fn par(t: &str, c: &str) -> gtk::Label { let l = txt(t, c); l.set_line_wrap(true); l.set_max_width_chars(1); l.set_hexpand(true); l }
pub fn lado(e: i32) -> gtk::Box { gtk::Box::new(gtk::Orientation::Horizontal, e) }
pub fn pilha(e: i32) -> gtk::Box { gtk::Box::new(gtk::Orientation::Vertical, e) }
pub fn bot(t: &str, c: &str, f: impl Fn(&gtk::Button) + 'static) -> gtk::Button { let b = gtk::Button::with_label(t); b.connect_clicked(f); classe(b, c) }
/// botão só com ícone: a dica diz o que ele faz
pub fn bico(i: &str, dica: &str, c: &str, f: impl Fn(&gtk::Button) + 'static) -> gtk::Button { let b = gtk::Button::new(); b.add(&ico(i, 18)); nome(&b, dica); b.connect_clicked(f); classe(b, c) }
pub fn nome<W: IsA<gtk::Widget>>(w: &W, t: &str) { w.set_tooltip_text(Some(t)); if let Some(a) = w.accessible() { a.set_name(t) } }
pub fn risco() -> gtk::Separator { let s = gtk::Separator::new(gtk::Orientation::Horizontal); s.set_margin_top(6); s.set_margin_bottom(6); s }
/// imagem de app: usa o tema de ícones
pub fn img(n: &str, tam: i32) -> gtk::Image { let i = if n.starts_with('/') { gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(n, tam, tam, true).map(|p| gtk::Image::from_pixbuf(Some(&p))).unwrap_or_default() } else { gtk::Image::from_icon_name(Some(n), gtk::IconSize::Dnd) }; i.set_pixel_size(tam); i }
pub fn gimg(g: Option<&gtk::gio::Icon>, tam: i32) -> gtk::Image { let i = g.map(|g| gtk::Image::from_gicon(g, gtk::IconSize::Dnd)).unwrap_or_else(|| gtk::Image::from_icon_name(Some("application-x-executable"), gtk::IconSize::Dnd)); i.set_pixel_size(tam); i }
pub fn limpa<C: IsA<gtk::Container>>(c: &C) { for f in c.children() { unsafe { f.destroy() } } }
/// interruptor com texto do lado
pub fn chave(t: &str, dica: &str, on: bool, f: impl Fn(bool) + 'static) -> gtk::Box {
    let l = lado(12); let c = pilha(0); c.pack_start(&txt(t, ""), false, false, 0); if !dica.is_empty() { c.pack_start(&par(dica, "dim peq"), false, false, 0) } c.set_hexpand(true); c.set_valign(gtk::Align::Center);
    let s = gtk::Switch::new(); s.set_active(on); s.set_valign(gtk::Align::Center); s.connect_state_set(move |_, v| { f(v); gtk::glib::Propagation::Proceed }); if let Some(a) = s.accessible() { a.set_name(t) } l.pack_start(&c, true, true, 0); l.pack_end(&s, false, false, 0); l.set_margin_top(6); l.set_margin_bottom(6); l
}
/// fila de botões em que só um fica marcado
pub fn opcoes(l: &[(&str, &str)], agora: &str, f: impl Fn(&str) + 'static) -> gtk::FlowBox {
    let b = fila(); let f = std::rc::Rc::new(f); let todos: std::rc::Rc<std::cell::RefCell<Vec<gtk::Button>>> = Default::default();
    for (k, n) in l { let (k2, f, t) = (k.to_string(), f.clone(), todos.clone()); let x = bot(n, "btn", move |x| { for y in t.borrow().iter() { liga(y, "on", y == x) } f(&k2) }); liga(&x, "on", *k == agora); todos.borrow_mut().push(x.clone()); b.add(&x) } b
}
pub fn fila() -> gtk::FlowBox { let b = gtk::FlowBox::new(); b.set_selection_mode(gtk::SelectionMode::None); b.set_max_children_per_line(30); b.set_column_spacing(6); b.set_row_spacing(6); b.set_homogeneous(false); b.set_hexpand(true); b }
/// barra que desliza; só avisa quando a pessoa para de mexer por um instante
pub fn desliza(min: f64, max: f64, passo: f64, v: f64, un: &'static str, f: impl Fn(f64) + 'static) -> gtk::Box {
    let l = lado(12); let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, passo); s.set_draw_value(false); s.set_value(v); s.set_hexpand(true); let t = txt(&format!("{v:.0}{un}"), "dim"); t.set_width_chars(6); t.set_xalign(1.);
    let (f, n) = (std::rc::Rc::new(f), std::rc::Rc::new(std::cell::Cell::new(0u32))); let t2 = t.clone(); s.connect_value_changed(move |s| { let v = s.value(); t2.set_text(&format!("{v:.0}{un}")); n.set(n.get() + 1); let (eu, n, f) = (n.get(), n.clone(), f.clone()); gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || if n.get() == eu { f(v) }); });
    l.pack_start(&s, true, true, 0); l.pack_end(&t, false, false, 0); l
}
pub fn rola<W: IsA<gtk::Widget>>(w: &W) -> gtk::ScrolledWindow { let s = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE); s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic); s.add(w); s }
/// deixa a janela aceitar transparência, se o compositor estiver ligado
pub fn vidro<W: IsA<gtk::Widget>>(w: &W) -> bool { let Some(t) = WidgetExt::screen(w) else { return false }; if let Some(v) = t.rgba_visual() { w.set_visual(Some(&v)) } t.is_composited() }
pub fn roda(c: &str) { let _ = gtk::glib::spawn_command_line_async(c); }
/// roda um comando fora da linha da tela e entrega a saída
pub fn saida(c: &[&str], f: impl FnOnce(bool, String) + 'static) {
    let c: Vec<String> = c.iter().map(|x| x.to_string()).collect();
    gtk::glib::MainContext::default().spawn_local(async move { if let Ok((ok, t)) = gtk::gio::spawn_blocking(move || std::process::Command::new(&c[0]).args(&c[1..]).stdin(std::process::Stdio::null()).output().map(|o| (o.status.success(), String::from_utf8_lossy(&o.stdout).to_string())).unwrap_or((false, String::new()))).await { f(ok, t) } });
}
/// devolve pro sistema a memória que uma janela grande usou, um instante depois de fechar
pub fn enxuga() { gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(900), || unsafe { libc::malloc_trim(0); }); }
