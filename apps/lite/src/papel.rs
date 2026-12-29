//! Wallpapers: os de pontinhos são pintados na hora, no tamanho da tela e nas cores do tema; os outros vêm de arquivo.
use crate::{conf::{papeis, Visual}, cor::rgb, ui::{caminho, CUBO}};
use gtk::{cairo::{Context, Filter, Format, ImageSurface}, gdk::prelude::*, gdk_pixbuf::Pixbuf};
use std::path::PathBuf;

type Campo = Box<dyn Fn(f64, f64) -> f64>;
fn rnd(x: f64, y: f64) -> f64 { let h = (x * 127.1 + y * 311.7).sin() * 43758.5453; h - h.floor() }
fn s3(t: f64) -> f64 { t * t * (3. - 2. * t) }
fn r1(x: f64, s: f64) -> f64 { let i = x.floor(); let f = s3(x - i); rnd(i, s) * (1. - f) + rnd(i + 1., s) * f }
fn r2(x: f64, y: f64) -> f64 { let (i, j) = (x.floor(), y.floor()); let (f, g) = (s3(x - i), s3(y - j)); (rnd(i, j) * (1. - f) + rnd(i + 1., j) * f) * (1. - g) + (rnd(i, j + 1.) * (1. - f) + rnd(i + 1., j + 1.) * f) * g }
fn estrela(x: f64, y: f64) -> f64 { if rnd(x, y) > 0.9975 { 2. } else { 0. } }
fn ou(a: f64, b: f64) -> f64 { if a != 0. { a } else { b } }
const CR: [[f64; 3]; 6] = [[-0.36, -0.29, 0.2], [0.24, -0.48, 0.12], [0.29, 0.1, 0.19], [-0.17, 0.33, 0.14], [-0.6, 0.17, 0.1], [0.02, -0.05, 0.07]];
fn lua(x: f64, y: f64, mx: f64, my: f64, r: f64) -> f64 {
    let (dx, dy) = ((x - mx) / r, (y - my) / r); let d = dx.hypot(dy);
    if d < 1. { let mut v = 0.16 + 0.95 * (-dx * 0.5 - dy * 0.35 + (1. - d * d).sqrt() * 0.75).max(0.); for c in CR { let q = (dx - c[0]).hypot(dy - c[1]) / c[2]; if q < 1. { v -= 0.3 * (1. - q * q * 0.6) } } return v }
    ou(estrela(x, y), 0.2 * (-(d - 1.) * 4.).exp())
}
/// desenha formas num mapa e devolve o brilho de cada ponto (e se tem algo ali)
fn mascara(w: i32, h: i32, f: impl Fn(&Context)) -> Vec<Option<f64>> {
    let mut s = ImageSurface::create(Format::ARgb32, w, h).unwrap(); if let Ok(c) = Context::new(&s) { f(&c) } let st = s.stride() as usize; let d = s.data().unwrap();
    (0..h as usize).flat_map(|y| { let d = &d; (0..w as usize).map(move |x| { let i = y * st + x * 4; (d[i + 3] > 127).then(|| d[i + 1] as f64 / 255.) }) }).collect()
}
fn fix_sentado(c: &Context) {
    let p = |d: &str, a: Option<(f64, f64)>| { let _ = c.save(); if let Some((x, y)) = a { c.translate(x, y); c.translate(-x, -y) } caminho(c, d); let _ = c.fill(); let _ = c.restore(); };
    p("M10 -2C26 4 45 1 51 -13C56 -25 51 -38 40 -45C42 -34 38 -25 29 -20C21 -16 14 -14 10 -13Z", None); p("M-19 1C-25 -8 -22 -22 -15 -32C-12 -38 -11 -42 -10 -47L10 -47C11 -42 12 -38 15 -32C22 -22 25 -8 19 1C10 3 -10 3 -19 1Z", None);
    p("M-20 -50C-19 -61 -10 -67 0 -67C10 -67 19 -61 20 -50L24 -44L16 -43C11 -38 -11 -38 -16 -43L-24 -44Z", None); p("M-18 -51C-28 -66 -33 -84 -29 -100C-17 -95 -5 -81 -1 -64Z", None); p("M18 -51C28 -66 33 -84 29 -100C17 -95 5 -81 1 -64Z", None);
}
fn campo(n: &str, wi: i32, hi: i32) -> Campo {
    let (w, h) = (wi as f64, hi as f64); let u = h / 360.;
    match n {
        "mar" => { let (mx, r, hz) = (w / 2., w.min(h) * 0.235, h * 0.6); Box::new(move |x, y| { if y <= hz { return lua(x, y, mx, h * 0.42, r) } let t = (y - hz) / (h - hz); let o = (y * 1.7 / (0.4 + t) + (x * 0.05 / (0.3 + t)).sin() * 2.).sin(); 0.07 + 0.09 * o + (1. - (x - mx).abs() / (r * (0.35 + t * 1.3))).max(0.) * (0.45 + 0.5 * o) }) }
        "montes" => { let l: Vec<_> = [(196., 128., 104., 3., 0.5), (258., 92., 78., 11., 0.78), (322., 62., 60., 27., 0.3)].iter().map(|&(b, a, l, s, k)| { let e: Vec<f64> = (0..wi).map(|x| { let q = x as f64 / u / l; let pico = 1. - (2. * r1(q, s) - 1.).abs(); u * (b - a * (pico * 0.7 + r1(q * 2.7, s + 1.) * 0.22 + r1(q * 8., s + 2.) * 0.08 - 0.2)) }).collect(); let p = ((5. * u).round() as i32).max(1); let n: Vec<f64> = (0..wi).map(|x| { let (i, f) = ((x - p).max(0), (x + p).min(wi - 1)); (e[f as usize] - e[i as usize]) / (f - i) as f64 }).collect(); (e, n, k, s, b) }).collect();
            Box::new(move |x, y| { let mut v = None; for (e, n, k, s, b) in &l { let i = x as usize; if y < e[i] { continue } let d = (y - e[i]) / u; let xx = (x + (y - e[i]) * 0.75 * if n[i] < 0. { 1. } else { -1. }).round().clamp(0., w - 1.) as usize; let luz = (0.5 - n[xx] * 0.75).clamp(0., 1.); let neve = ((b - 26. - y / u) / 60.).max(0.) * 46. * (0.45 + 0.9 * r1(x / u / 5. + d * 0.12, s + 5.)); v = Some(if d < neve { k * (0.5 + 0.75 * luz) } else { k * (0.1 + 0.34 * luz) * (1. - d / 150.).max(0.35) } + 0.22 * k * (d / 170.).min(1.)) } v.unwrap_or_else(|| lua(x, y, w * 0.74, h * 0.2, h * 0.1)) }) }
        "floresta" => { let l: Vec<(Vec<f64>, f64)> = [(232., 46., 26., 5., 0.4), (276., 72., 38., 9., 0.2), (338., 118., 62., 17., 0.015)].iter().map(|&(b, al0, lg, s, k)| ((0..wi).map(|x| { let x = x as f64; let mut t: f64 = b + 10. * (x / u / 90. + s).sin(); let q = x / u / lg; for c in (q.floor() as i32 - 1)..=(q.floor() as i32 + 1) { let c = c as f64; let cx = c + 0.5 + (rnd(c, s) - 0.5) * 0.5; let al = al0 * (0.55 + 0.6 * rnd(c, s + 1.)); let dx = (q - cx).abs() / 0.56; if dx < 1. { let g = 1. - dx; let dente = (g * 6. % 1.) * 0.13; t = t.min(b + 8. - al * (g - dente * (1. - g)).max(0.)) } } t * u }).collect(), k)).collect();
            Box::new(move |x, y| { let mut v = None; for (e, k) in &l { let e = e[x as usize]; if y >= e { v = Some(k + ((y - e) / u / 230.).min(0.3) * if *k > 0.1 { 1. } else { 0.12 }) } } v.unwrap_or_else(|| lua(x, y, w * 0.5, h * 0.36, h * 0.2).max(0.3 * ((y / u - 120.) / 200.).max(0.))) }) }
        "anel" => { let (r, mx, my, c, s) = (h * 0.235, w * 0.5, h * 0.47, (-0.36f64).cos(), (-0.36f64).sin()); Box::new(move |x, y| { let (dx, dy) = ((x - mx) / r, (y - my) / r); let (xx, yy) = (dx * c - dy * s, dx * s + dy * c); let d = dx.hypot(dy); let a = xx.hypot(yy / 0.27); if a > 1.35 && a < 2.35 && !(a > 1.86 && a < 1.94) && (yy > 0. || d >= 1.) { return (0.42 + 0.4 * r1(a * 14., 4.)) * if yy > 0. { 1. } else { 0.7 } } if d < 1. { return (-dx * 0.55 - dy * 0.4 + (1. - d * d).sqrt() * 0.7).max(0.03) * (0.78 + 0.24 * (yy * 11. + (xx * 3.).sin() * 0.5).sin()) } ou(estrela(x, y), 0.13 * (-(d - 1.) * 2.).exp()) }) }
        "linhas" => Box::new(move |x, y| { let (xx, yy) = (x / u / 105., y / u / 105.); let f = (r2(xx, yy) * 0.68 + r2(xx * 2.1 + 9., yy * 2.1) * 0.32) * 11.; if (f - f.round()).abs() < 0.075 { if f.round() as i32 % 4 != 0 { 0.5 } else { 0.95 } } else { 0.015 } }),
        "cubo" => { let k = h * 0.56 / 96.; let m = mascara(wi, hi, |c| { c.translate(w / 2. - 50. * k, h * 0.5 - 50. * k); c.scale(k, k); for (p, l) in CUBO { c.set_source_rgb(l / 255., l / 255., l / 255.); caminho(c, p); let _ = c.fill(); } }); Box::new(move |x, y| m[y as usize * wi as usize + x as usize].unwrap_or_else(|| ou(estrela(x, y), 0.16 * (-((x - w / 2.).hypot(y - h / 2.) / (h * 0.42)).powi(2)).exp()))) }
        "luar" => { let (r, mx, my) = ((h * 0.345).min(w * 0.24), w * 0.745, h * 0.435); let (fx, fy, fs) = (mx - r * 0.1, my + r * 0.9, r * 1.24); let m = mascara(wi, hi, |c| { c.set_source_rgb(0., 0., 0.); c.translate(fx, fy); c.scale(fs / 100., fs / 100.); fix_sentado(c) });
            const C: [[f64; 3]; 8] = [[-0.42, -0.34, 0.21], [0.18, -0.56, 0.13], [0.42, -0.08, 0.2], [-0.62, 0.16, 0.13], [0.1, -0.22, 0.09], [-0.1, -0.68, 0.08], [0.66, 0.3, 0.11], [-0.24, 0.02, 0.1]];
            let mo: [(f64, Box<dyn Fn(f64) -> f64>); 2] = [(0.3, Box::new(move |x| fy - r * 0.2 + r * 0.15 * ((x - fx) / r * 1.3 + 2.1).sin() + r * 0.05 * ((x - fx) / r * 3.1).sin())), (0.56, Box::new(move |x| fy + r * 0.3 - r * 0.315 * (-((x - fx) / r / 1.25).powi(2)).exp() + r * 0.05 * ((x - fx) / r * 2. + 0.6).sin()))];
            Box::new(move |x, y| { if let Some(v) = m[y as usize * wi as usize + x as usize] { return v } for (k, f) in mo.iter().rev() { let e = f(x); if y >= e { let s = f(x + 2.) - f(x - 2.); let p = (y - e) / r; let lo = ((x / w - 0.49) / 0.2).clamp(0., 1.).powf(1.4); return lo * k * (0.8 - s * 0.35).max(0.12) * (1. - p * 1.15).max(0.05) + 0.03 * lo * (p * 40. + x / 17.).sin() } }
                let (dx, dy) = ((x - mx) / r, (y - my) / r); let d = dx.hypot(dy); if d < 1. { let mut v = 0.5 + 0.5 * (1. - d * d).sqrt() - dx * 0.1 - dy * 0.08; for c in C { let q = (dx - c[0]).hypot(dy - c[1]) / c[2]; if q < 1. { v -= 0.24 * (1. - q * q * 0.7) } } return v.max(0.32) } if (x > w * 0.53 || y < h * 0.1) && rnd(x, y) > 0.9984 { return 2. } (0.27 * (-(d - 1.) * 3.).exp() - 0.035).max(0.) }) }
        "liso" => Box::new(|_, _| 0.),
        _ => { let r = w.min(h) * 0.235; let dn: Vec<(f64, f64, f64, f64, f64)> = vec![(232., 14., 70., 1., 0.34), (262., 22., 96., 3.4, 0.55), (304., 24., 124., 0.6, 0.8)];
            Box::new(move |x, y| { let mut v = None; for &(yy, a, l, p, k) in &dn { let f = |x: f64| u * (yy + a * (x / u / l + p).sin() + a * 0.28 * (x / u / l * 2.4 + p).sin()); let e = f(x); if y >= e { let s = f(x + 2.) - f(x - 2.); v = Some(k * (0.62 + s * 0.42).max(0.05) * (1. - (y - e) / 80. / u).max(0.12) + 0.05 * ((y - e) * 0.8 + x / 22.).sin()) } } v.unwrap_or_else(|| lua(x, y, w / 2., h * 0.38, r)) }) }
    }
}
/// pinta em w × h pontos: com pontinhos (pixel) ou em tons lisos
fn pinta(n: &str, v: &Visual, w: i32, h: i32, pontos: bool) -> ImageSurface {
    let t = v.tinta(); let (a, b) = (rgb(&t.bg), rgb(&t.acc)); let f = campo(n, w, h); let (wu, hu) = (w as usize, h as usize);
    let mut e: Vec<f32> = (0..hu).flat_map(|y| { let f = &f; (0..wu).map(move |x| f(x as f64, y as f64) as f32) }).collect();
    let mut s = ImageSurface::create(Format::Rgb24, w, h).unwrap(); let st = s.stride() as usize; { let mut d = s.data().unwrap(); let mut poe = |x: usize, y: usize, c: [f64; 3]| { let i = y * st + x * 4; d[i] = c[2] as u8; d[i + 1] = c[1] as u8; d[i + 2] = c[0] as u8 };
        for y in 0..hu { for k in 0..wu { let ida = y % 2 == 0; let x = if ida { k } else { wu - 1 - k }; let j = y * wu + x; if !pontos { let q = (e[j] as f64).clamp(0., 1.); poe(x, y, [a[0] + (b[0] - a[0]) * q, a[1] + (b[1] - a[1]) * q, a[2] + (b[2] - a[2]) * q]); continue }
            let o = e[j] > 0.5; let r = (e[j].clamp(0., 1.) - if o { 1. } else { 0. }) / 16.; poe(x, y, if o { b } else { a }); let tem = |s: i32| { let z = x as i32 + if ida { s } else { -s }; (z >= 0 && z < w).then_some(z as usize) }; let baixo = y + 1 < hu;
            if let Some(z) = tem(1) { e[y * wu + z] += r * 7.; if baixo { e[(y + 1) * wu + z] += r } } if baixo { e[(y + 1) * wu + x] += r * 5.; if let Some(z) = tem(-1) { e[(y + 1) * wu + z] += r * 3. } } } } } s
}
pub fn eh_ponto(n: &str) -> bool { n == "liso" || crate::conf::PONTILHADOS.contains(&n) }
/// arquivo do wallpaper: um dos nossos ou uma foto da pessoa
pub fn arquivo(n: &str) -> Option<PathBuf> { if n.starts_with('/') { return Some(n.into()) } ["jpg", "png"].iter().map(|e| papeis().join(format!("{n}.{e}"))).find(|p| p.exists()) }

/// a imagem pronta no tamanho da tela
pub fn faz(v: &Visual, w: i32, h: i32) -> ImageSurface {
    let fim = ImageSurface::create(Format::Rgb24, w, h).unwrap(); let Ok(c) = Context::new(&fim) else { return fim }; let limpo = v.estilo != "pixel"; let px = |n: &str| { let k = if limpo { 1.5 } else { (h as f64 / 360.).floor().clamp(2., 8.).max(if h > 700 { 3. } else { 2. }) }; let s = pinta(n, v, (w as f64 / k).ceil() as i32, (h as f64 / k).ceil() as i32, !limpo); c.scale(k, k); let _ = c.set_source_surface(&s, 0., 0.); c.source().set_filter(if limpo { Filter::Bilinear } else { Filter::Nearest }); let _ = c.paint(); };
    if eh_ponto(&v.papel) { px(&v.papel); return fim }
    match arquivo(&v.papel).and_then(|a| abre(&a, w, h)) { Some(p) => { let (iw, ih) = (p.width() as f64, p.height() as f64); let k = (w as f64 / iw).max(h as f64 / ih); c.translate((w as f64 - iw * k) / 2., (h as f64 - ih * k) / 2.); c.scale(k, k); c.set_source_pixbuf(&p, 0., 0.); if iw < 700. { c.source().set_filter(Filter::Nearest) } let _ = c.paint(); } None => px("dunas") } fim
}
/// abre já do tamanho que vai usar, pra uma foto enorme não encher a memória
fn abre(a: &std::path::Path, w: i32, h: i32) -> Option<Pixbuf> { let (iw, ih) = Pixbuf::file_info(a).map(|x| (x.1, x.2)).unwrap_or((w, h)); let k = (w as f64 / iw as f64).max(h as f64 / ih as f64); let p = if k >= 1. { Pixbuf::from_file(a) } else { Pixbuf::from_file_at_scale(a, (iw as f64 * k).ceil() as i32, (ih as f64 * k).ceil() as i32, true) }; p.ok().map(|p| p.apply_embedded_orientation().unwrap_or(p)) }

/// cor que mais chama atenção numa foto: vira o destaque do tema
pub fn cor_da_foto(a: &str) -> Option<(String, String)> {
    let p = Pixbuf::from_file_at_scale(a, 40, 40, false).ok()?; let (st, n) = (p.rowstride() as usize, p.n_channels() as usize); let d = p.read_pixel_bytes(); let mut m = (-1., [240., 240., 240.]);
    for y in 0..p.height() as usize { for x in 0..p.width() as usize { let i = y * st + x * n; let c = [d[i] as f64, d[i + 1] as f64, d[i + 2] as f64]; let (a, z) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2])); let v = (a - z) * if a > 90. { 1. } else { 0.4 }; if v > m.0 { m = (v, c) } } }
    let acc = crate::cor::hex(m.1); Some((crate::cor::mix("#0a0a0a", &acc, 0.06), acc))
}

/// uma troca acontecendo: o velho embaixo, o novo entrando
pub struct Troca { pub tipo: i32, pub velho: ImageSurface, pub w: f64, pub h: f64, pub x: f64, pub y: f64, pub cor: String, sorte: Vec<f64>, fix: [Option<ImageSurface>; 2] }
fn lim(t: f64) -> f64 { t.clamp(0., 1.) } fn suave(t: f64) -> f64 { if t < 0.5 { 4. * t * t * t } else { 1. - (2. - 2. * t).powi(3) / 2. } } fn sai(t: f64) -> f64 { 1. - (1. - t).powi(3) }
impl Troca {
    pub fn nova(tipo: i32, velho: ImageSurface, x: f64, y: f64, cor: String) -> Self {
        let (w, h) = (velho.width() as f64, velho.height() as f64); let mut a = rnd(w, x) * 0.3; let sorte = (0..(w / 18.) as usize + 2).map(|i| { a = (a + (rnd(i as f64, y) - 0.5) * 0.16).clamp(0., 0.4); a }).collect();
        let abre = |n: &str| std::fs::File::open(crate::conf::dados().join("fix").join(n)).ok().and_then(|mut f| ImageSurface::create_from_png(&mut f).ok()); Troca { tipo, w, h, x, y, cor, sorte, fix: if tipo == 10 { [abre("anda0.png"), abre("anda1.png")] } else { [None, None] }, velho }
    }
    pub fn dura(&self) -> f64 { match self.tipo { 2 => 600., 3 => 850., 4 => 750., 5 => 900., 6 => 800., 7 => 900., 8 => 1250., 9 => 1300., _ => 1700. } }
    pub fn desenha(&self, c: &Context, novo: &ImageSurface, t: f64) {
        let (w, h) = (self.w, self.h); let _ = c.save(); let _ = c.set_source_surface(&self.velho, 0., 0.); let _ = c.paint(); let poe = |dx: f64, dy: f64| { let _ = c.set_source_surface(novo, dx, dy); let _ = c.paint(); }; let co = rgb(&self.cor); let cor = |a: f64| c.set_source_rgba(co[0] / 255., co[1] / 255., co[2] / 255., a);
        let hexa = |r: f64, a: f64| { c.new_path(); for i in 0..6 { let q = a + i as f64 * PI3 - PI3 * 1.5; c.line_to(self.x + q.cos() * r, self.y + q.sin() * r) } c.close_path() };
        match self.tipo {
            2 => { let _ = c.set_source_surface(novo, 0., 0.); let _ = c.paint_with_alpha(suave(t)); }
            3 => { let r = self.x.max(w - self.x).hypot(self.y.max(h - self.y)) + 4.; c.arc(self.x, self.y, r * suave(t), 0., 7.); c.clip(); poe(0., 0.) }
            4 => { c.rectangle(0., 0., w * suave(t), h); c.clip(); poe(0., 0.) }
            5 => { let n = (w / 170.).round().max(5.) as i32; let inc = h * 0.28; let l = (w + inc) / n as f64; for i in 0..n { let p = suave(lim((t - i as f64 / n as f64 * 0.45) / 0.55)); if p == 0. { continue } let x = i as f64 * l; let dy = (1. - p) * h * if i % 2 == 1 { 1. } else { -1. }; let _ = c.save(); c.move_to(x + 1., 0.); c.line_to(x + l + 1., 0.); c.line_to(x + l - inc + 1., h); c.line_to(x - inc, h); c.close_path(); c.clip(); c.rectangle(0., dy, w, h); c.clip(); poe(0., dy); let _ = c.restore(); } }
            6 => { let n = (h / 64.).round().max(8.) as i32; let l = h / n as f64; for i in 0..n { let p = sai(lim((t - i as f64 / n as f64 * 0.4) / 0.6)); if p > 0. { c.rectangle(0., i as f64 * l, w, (l * p + p).min(l + 1.)) } } c.clip(); poe(0., 0.) }
            7 => { const M: [f64; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.]; let l = 36.; for y in 0..(h / l).ceil() as usize { for x in 0..(w / l).ceil() as usize { let (xx, yy) = (x as f64 * l, y as f64 * l); if M[(y & 3) * 4 + (x & 3)] / 16. * 0.45 + (xx / w + yy / h) / 2. * 0.45 + rnd(xx, yy) * 0.1 <= t { c.rectangle(xx, yy, l, l) } } } c.clip(); poe(0., 0.) }
            8 => { let rr = self.x.max(w - self.x).hypot(self.y.max(h - self.y)) * 1.18; let m = w.min(h) * 0.13; let q = t / 0.38 - 1.; let r = if t < 0.38 { m * (1. + 1.6 * q.powi(3) + 0.6 * q * q) } else { m + (rr - m) * lim((t - 0.46) / 0.54).powi(3) }; let a = if t < 0.38 { (1. - sai(t / 0.38)) * -1.2 } else { 0. }; if r > 0. { let _ = c.save(); hexa(r, a); c.clip(); poe(0., 0.); let _ = c.restore(); let o = 1. - lim((t - 0.46) / 0.3); if o > 0. { cor(o); c.set_line_width(3.); hexa(r, a); let _ = c.stroke(); for j in [1, 3, 5] { let q = a + j as f64 * PI3 - PI3 * 1.5; c.move_to(self.x, self.y); c.line_to(self.x + q.cos() * r, self.y + q.sin() * r) } let _ = c.stroke(); } } }
            9 => { poe(0., 0.); let l = 18.; for (i, s) in self.sorte.iter().enumerate() { let p = lim((t - s) / 0.6); let dy = p * p * h * 1.02; if dy < h { let _ = c.save(); c.rectangle(i as f64 * l, dy, l, h); c.clip(); let _ = c.set_source_surface(&self.velho, 0., dy); let _ = c.paint(); let _ = c.restore(); } } }
            _ => { let k = (h / 190.).round().max(3.); let s = self.fix[(t * 1700. / 90.) as usize % 2].as_ref(); let (sw, sh) = s.map_or((29., 22.), |s| (s.width() as f64, s.height() as f64)); let xx = -20. + (w + 40. + sw * k) * (t * 0.75 + t * t * 0.25); let y0 = h * 0.72;
                let borda: Vec<(f64, f64)> = (0..=(h / 12.) as i32).map(|i| { let y = i as f64 * 12.; let q = (y - y0) / if y < y0 { y0 } else { h - y0 }; (((xx - q * q * w * 0.16 + (y / 46. + t * 34.).sin() * 5.) / 6.).round() * 6., y) }).collect();
                let _ = c.save(); for (x, y) in &borda { if *x > 0. { c.rectangle(0., *y, *x, 12.) } } c.clip(); poe(0., 0.); let _ = c.restore(); cor(1.); for (x, y) in &borda { c.rectangle(x - 3., *y, 6., 12.) } let _ = c.fill();
                if let Some(s) = s { c.translate(xx - 4., y0 - sh * k / 2. - (t * 40.).sin().abs() * 6.); c.scale(k, k); let _ = c.set_source_surface(s, 0., 0.); c.source().set_filter(Filter::Nearest); let _ = c.paint(); } }
        } let _ = c.restore();
    }
}
const PI3: f64 = std::f64::consts::PI / 3.;
