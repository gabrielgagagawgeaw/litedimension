//! Os três joguinhos do Fix, pra jogar enquanto algo baixa: Fix Runner, Catch e Fix Rally.
//! Tudo desenhado numa tela de 320x200 e esticado sem borrar. Parado, não gasta nada: só roda durante a partida.
use crate::{conf, ui::*};
use gtk::{cairo::{Antialias, Context, Filter, Format, ImageSurface}, gdk, glib::{self, Propagation}, prelude::*};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, rc::Rc};
const W: f64 = 320.; const H: f64 = 200.; /** linha do chão */ const G: f64 = 172.;

// ---------- desenhos: cada letra é uma cor ----------
const CORPO: &[&str] = &["................K.....K...", "................KK...KK...", "................KDK..KDK..", "................KDK.KKDK..", "................KDDKKDDK..", ".................KKKKKKK..", "................KKKKKKKKK.", "................KKKKWWWKKK", "WW..............KKKKKWWKKKK", "WWW.............KKKDDDDDDKK", "WWWK........GG..KKKDDDDK..", ".KKKK...GGGGGGGGGGGGG.....", "..KKKKK.G..KKKKKGGGGGK....", "...KKKKKKKKKKKKKKKKKK.....", "....KKKKKKKKKKKKKKKKKK....", ".....KKKKKKKKKKKKKKKKK....", "......KKKKKKKKKKKKKKK....."];
const BAIXO: &[&str] = &["WW..........KKKKKK........", "WWW..........KDDDKKKKKK...", "WWWK......GG..KKKKKWWWKK..", ".KKKK.GGGGGGGGGKKKKKWWKKK.", "..KKKKKG.KKKKGGGKKDDDDDDKK", "...KKKKKKKKKKKGGGKDDDDK...", "....KKKKKKKKKKKKKKK.......", ".....KKKKKKKKKKKKKK......."];
const P1: &[&str] = &["......KKK.......KKK.......", ".....KKK.........KKK......", "....DD............DD......"];
const P2: &[&str] = &[".......KKK.....KKK........", "........KKK...KKK.........", ".........DD..DD..........."];
const FRENTE: &[&str] = &[".K........", ".KK.......", ".KDK......", ".KDDK.....", ".KDDDK....", "..KDDKKKKK", "..KKKKKKKK", ".KKKKKKKKK", ".KWWWKKKKK", ".KKWWKKKKK", "..DDDKKKKK", "...DDDDKKK", "....DDDDKK", "...GGGGGGG", "...GGGGGGG", "...KKKKKKK", "..KKKKKKKK", "..KKKKKKKK", "..KKKKKKKK", "..DDDKKDDD"];
const PEIXE: &[&str] = &["S...SSSSS...", "SS.SSSSSSSS.", "SSSSSSSSKSSS", "SS.SSSSSSSS.", "S...SSSSS..."];
const BOTA: &[&str] = &["DDDDD.....", "DDDDD.....", "GGGGG.....", "DDDDD.....", "DDDDDD....", "DDDDDDDDD.", "DDDDDDDDDD", "WWWWWWWWWW"];
const BOLA: &[&str] = &["..VVVV..", ".VVVVVV.", "VVWWVVVV", "VVWVVVVV", "VVVVVVVV", "VVVVVVVV", ".VVVVVV.", "..VVVV.."];
const ADAGA: &[&str] = &["..........K.......", "..SSSSSSSSKDDDD...", "SSWWWWWWWWKDGDDK..", "..SSSSSSSSKDDDD...", "..........K......."];
const RODA: &[&str] = &["...KKKKKK...", "..KKKKKKKK..", ".KKKKKGKKKK.", "KKKKGGGGKKKK", "KKKGGKKGGKKK", "KKKGKWWKGKKK", "KKKKKWWKKKKK", "KKKGGKKGGKKK", "KKKKGGGGKKKK", ".KKKKGKKKKK.", "..KKKKKKKK..", "...KKKKKK..."];
const MOEDA: &[&str] = &["...VVVVVV...", "..VVVVKKVVV.", ".VVVKKKKVVV.", "VVVKWWWWKVVV", "VVVKWWWWKVVV", "VVVKVVVVKVVV", "VVVKVVVVKVVV", "VVVKVVVVKVVV", "VVVKVVVVKVVV", ".VVVKKKKVVV.", "..VVVVVVVV..", "...VVVVVV..."];
const CARRO: &[&str] = &[".............K.....K..................", ".............KK...KK..................", ".............KDK..KDK.................", ".............KDK.KKDK.................", ".............KDDKKDDK.................", "..............KKKKKKK.................", ".............KKKKKKKKK................", ".............KKKKWWWKKK...............", ".............KKKKKWWKKKK..............", ".............KKKDDDDDDKK..............", ".............KKKDDDDK.................", ".........GGGGGGGKKKK....KK............", ".KKKKKKKKKGGGGKKKKKKK....KK...........", "KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK.....", "KWKDDDDDDDDDDDDDDKKKKKKKKKKKKKKKKKKK..", "KWKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKWW", "KKKDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDKWW", "KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK", ".KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK."];
fn cor(l: u8) -> u32 { match l { b'K' => 0x131316, b'D' => 0x4a4a52, b'G' => 0xa9a9b0, b'W' => 0xf6f6f6, b'S' => 0xd4d4da, b'L' => 0x8d8d95, b'V' => 0x2fd158, _ => 0x2b2f33 } }
fn tinta(c: &Context, h: u32) { c.set_source_rgb((h >> 16 & 255) as f64 / 255., (h >> 8 & 255) as f64 / 255., (h & 255) as f64 / 255.) }
fn ret(c: &Context, h: u32, x: f64, y: f64, l: f64, a: f64) { tinta(c, h); c.rectangle(x, y, l, a); let _ = c.fill(); }
/// vira imagem, com um contorno de 1 ponto em volta; `claro` deixa apagadinho, pras árvores de longe
fn sprite<S: AsRef<str>>(m: &[S], contorno: u8, claro: bool) -> ImageSurface {
    let l: Vec<&[u8]> = m.iter().map(|x| x.as_ref().as_bytes()).collect(); let (w, h) = (l.iter().map(|r| r.len()).max().unwrap_or(1) as i32, l.len() as i32); let em = |x: i32, y: i32| if y < 0 || x < 0 { None } else { l.get(y as usize).and_then(|r| r.get(x as usize)).copied().filter(|c| *c != b'.') };
    let s = ImageSurface::create(Format::ARgb32, w + 2, h + 2).unwrap(); let c = Context::new(&s).unwrap(); c.set_antialias(Antialias::None);
    for y in -1..=h { for x in -1..=w { let p = match em(x, y) { Some(k) => cor(k), None if em(x + 1, y).or(em(x - 1, y)).or(em(x, y + 1)).or(em(x, y - 1)).is_some() => cor(contorno), None => continue }; let p = if claro { let k = |d: u32, a: f64| ((p >> d & 255) as f64 * 0.38 + a * 0.62) as u32; k(16, 158.) << 16 | k(8, 158.) << 8 | k(0, 166.) } else { p }; ret(&c, p, (x + 1) as f64, (y + 1) as f64, 1., 1.) } } drop(c); s
}
/// pinheiro com neve, feito linha por linha
fn pinheiro(h: i32, claro: bool) -> ImageSurface {
    let w = (h as f64 * 0.62).round() as i32 | 1; let (meio, copa) = (w / 2, h - 4); let andar = (copa as f64 / 3.).ceil() as i32;
    let m: Vec<String> = (0..h).map(|y| { let mut r = vec![b'.'; w as usize]; if y >= copa { for x in -1..=1 { r[(meio + x) as usize] = b'D' } } else { let (a, k) = ((y / andar) as f64, (y % andar) as f64 / (andar - 1).max(1) as f64); let l = ((a * 0.19 + k * 0.32 + 0.02) * w as f64 * 0.95 + 0.3).round() as i32; for x in -l.min(meio)..=l.min(meio) { r[(meio + x) as usize] = if k < 0.45 || (x.abs() >= l - 1 && k < 0.85) { b'W' } else { b'P' } } } String::from_utf8(r).unwrap() }).collect(); sprite(&m, b'K', claro)
}
struct Img { corre: [ImageSurface; 2], baixo: [ImageSurface; 2], frente: ImageSurface, carro: ImageSurface, roda: ImageSurface, moeda: ImageSurface, floresta: Vec<ImageSurface>, peixe: ImageSurface, bota: ImageSurface, bola: ImageSurface, adaga: ImageSurface, pinheiro: Vec<ImageSurface> }
impl Img { fn nova() -> Self {
    let junta = |a: &[&'static str], b: &[&'static str]| sprite(&[a, b].concat(), b'W', false); let f: Vec<String> = FRENTE.iter().map(|r| format!("{r}{}", r.chars().rev().collect::<String>())).collect();
    Img { corre: [junta(CORPO, P1), junta(CORPO, P2)], baixo: [junta(BAIXO, &P1[1..]), junta(BAIXO, &P2[1..])], frente: sprite(&f, b'W', false), carro: sprite(CARRO, b'W', false), roda: sprite(RODA, b'W', false), moeda: sprite(MOEDA, b'K', false), floresta: [30, 38, 46].map(|h| pinheiro(h, true)).into(), peixe: sprite(PEIXE, b'K', false), bota: sprite(BOTA, b'W', false), bola: sprite(BOLA, b'K', false), adaga: sprite(ADAGA, b'K', false), pinheiro: [18, 23, 29].map(|h| pinheiro(h, false)).into() }
} }
fn blit(c: &Context, i: &ImageSurface, x: f64, y: f64) { let _ = c.set_source_surface(i, x.round(), y.round()); c.source().set_filter(Filter::Nearest); let _ = c.paint(); }
fn rnd(a: f64, b: f64) -> f64 { a + glib::random_double() * (b - a) }
/// número "sorteado" que é sempre o mesmo pro mesmo lugar do mapa
fn fixo(i: f64, k: f64) -> f64 { ((i * k).sin() * 1000.).abs() % 1. }

// ---------- cenário: a noite vira dia conforme o download anda ----------
fn ceu(c: &Context, k: f64) {
    let m = |a: f64, b: f64, k: f64| (a + (b - a) * k).round(); let (a, b) = (m(92., 205., k), m(150., 238., k)); for i in 0..6 { let v = m(a, b, i as f64 / 5.) as u32; let h = v << 16 | v << 8 | (v + 5).min(255); let y = i as f64 * 30.; ret(c, h, 0., y, W, 30.); if i > 0 { let mut x = 0.; while x < W { c.rectangle(x, y - 2., 2., 2.); x += 4. } let _ = c.fill(); } }
    let (mx, my) = (250., 48.); let mut y = -22.; while y <= 22. { let l = ((22. * 22. - y * y as f64).sqrt() / 2.).round() * 2.; ret(c, 0xececec, mx - l, my + y, l * 2., 2.); y += 2. } for (x, y, s) in [(-12., -8., 8.), (4., 4., 10.), (-6., 12., 4.), (8., -12., 4.)] { ret(c, 0xd2d2d4, mx + x, my + y, s, s) }
}
fn duna(c: &Context, x0: f64, y: f64, a: f64, l: f64, cor: u32) { tinta(c, cor); let mut x = 0.; while x < W { let t = ((y + ((x + x0) / l).sin() * a + ((x + x0) / l * 2.3).sin() * a * 0.3) / 2.).round() * 2.; c.rectangle(x, t, 2., H - t); x += 2. } let _ = c.fill(); }
fn neve(c: &Context) { ret(c, 0xf4f4f4, 0., G - 2., W, H); ret(c, 0x131316, 0., G + 1., W, 1.) }

/// o que a pessoa está apertando
#[derive(Default, Clone)] struct Entra { acao: bool, baixo: bool, dir: f64, alvo: Option<f64> }

// ---------- 1. Fix Runner ----------
struct Obs { adaga: bool, im: usize, x: f64, y: f64, w: f64, h: f64, v: f64 }
struct Runner { p: f64, x: f64, v: f64, y: f64, vy: f64, baixo: bool, t: f64, prox: f64, obs: Vec<Obs> }
impl Runner {
    fn novo() -> Self { Runner { p: 0., x: 0., v: 135., y: 0., vy: 0., baixo: false, t: 0., prox: 230., obs: vec![] } }
    fn passo(&mut self, dt: f64, e: &mut Entra, im: &Img) -> bool {
        self.t += dt; self.v = (self.v + dt * 3.4).min(310.); self.x += self.v * dt; self.p += self.v * dt * 0.08; self.baixo = e.baixo; if e.acao && self.y == 0. && !e.baixo { self.vy = 292.; e.acao = false }
        if self.vy != 0. || self.y > 0. { self.vy -= if e.baixo { 2100. } else { 900. } * dt; self.y += self.vy * dt; if self.y <= 0. { self.y = 0.; self.vy = 0. } } self.prox -= self.v * dt;
        if self.prox <= 0. {
            if self.p > 90. && rnd(0., 1.) < 0.34 { self.obs.push(Obs { adaga: true, im: 0, x: W + 10., y: G - 24., w: 18., h: 5., v: 1.28 }) }
            else { let n = if self.p > 160. && rnd(0., 1.) < 0.3 { 2 } else { 1 }; let mut x = W + 10.; for _ in 0..n { let k = rnd(0., if n > 1 { 2. } else { 3. }) as usize; let i = &im.pinheiro[k.min(2)]; let (w, h) = (i.width() as f64, i.height() as f64); self.obs.push(Obs { adaga: false, im: k.min(2), x, y: G - h + 2., w, h, v: 1. }); x += w - 2. } }
            self.prox = self.v * rnd(0.95, 1.7) + 30.;
        }
        let (ax, ay, aw, ah) = (40., G - self.y - if self.baixo { 9. } else { 18. }, 18., if self.baixo { 8. } else { 16. }); for o in &mut self.obs { o.x -= self.v * o.v * dt; let m = if o.adaga { 1. } else { 4. }; if o.x + m < ax + aw && o.x + o.w - m > ax && o.y + m < ay + ah && o.y + o.h > ay { return true } } self.obs.retain(|o| o.x > -40.); false
    }
    fn desenha(&self, c: &Context, im: &Img, k: f64) {
        ceu(c, k); duna(c, self.x * 0.15, 128., 11., 46., 0xa2a2a8); duna(c, self.x * 0.35, 150., 7., 34., 0xc4c4c9); neve(c); for i in 0..14 { let x = (i as f64 * 53. - self.x).rem_euclid(742.) - 20.; ret(c, 0xc9c9ce, x.round(), G + 5. + (i * 7 % 20) as f64, 5. + (i % 3 * 4) as f64, 1.) }
        for o in &self.obs { blit(c, if o.adaga { &im.adaga } else { &im.pinheiro[o.im] }, o.x, o.y) } let f = if self.y > 0. { 0 } else { (self.t * 11.) as usize % 2 }; let i = if self.baixo { &im.baixo[f] } else { &im.corre[f] }; blit(c, i, 34., G + 2. - i.height() as f64 - self.y);
    }
}
// ---------- 2. Catch ----------
#[derive(PartialEq, Clone, Copy)] enum Cai { Peixe, Bola, Bota }
struct Catch { p: i64, x: f64, m: f64, prox: f64, ux: f64, q: Vec<(Cai, f64, f64, bool)>, n: u32, flash: f64 }
impl Catch {
    fn novo() -> Self { Catch { p: 0, x: 160., m: 1., prox: 0.3, ux: 160., q: vec![], n: 0, flash: 0. } }
    fn passo(&mut self, dt: f64, e: &Entra) -> bool {
        self.flash = (self.flash - dt).max(0.); let vel = 200. * self.m.sqrt(); if let Some(a) = e.alvo { let d = a - self.x; self.x += d.signum() * d.abs().min(vel * 1.7 * dt) } else { self.x += e.dir * vel * dt } self.x = self.x.clamp(14., W - 14.); self.m = (self.m + dt * 0.006).min(3.2); self.prox -= dt * self.m;
        if self.prox <= 0. { let x = (self.ux + rnd(-1., 1.) * 130.).clamp(18., W - 18.); self.n += 1; self.q.push((if self.n % 6 == 0 { Cai::Bola } else { Cai::Peixe }, x, -10., false)); self.ux = x; if self.n > 2 && rnd(0., 1.) < 0.5 { let mut b = rnd(16., W - 16.); while (b - x).abs() < 46. { b = rnd(16., W - 16.) } self.q.push((Cai::Bota, b, -10. - rnd(18., 34.), false)) } self.prox = 1.25 }
        let topo = G - 32.; for o in &mut self.q { let antes = o.2; o.2 += 62. * self.m * dt; if antes < topo && o.2 >= topo && (o.1 - self.x).abs() < 14. { if o.0 == Cai::Bota { return true } o.3 = true; self.p += 1; if o.0 == Cai::Bola { self.m = (self.m * 1.14).min(3.2); self.flash = 0.5 } } else if o.2 > G - 4. { if o.0 != Cai::Bota { return true } o.3 = true } } self.q.retain(|o| !o.3); false
    }
    fn desenha(&self, c: &Context, im: &Img, k: f64) {
        ceu(c, k); duna(c, 60., 146., 9., 40., 0xa2a2a8); neve(c); for o in &self.q { let i = match o.0 { Cai::Peixe => &im.peixe, Cai::Bola => &im.bola, Cai::Bota => &im.bota }; blit(c, i, o.1 - i.width() as f64 / 2., o.2 - i.height() as f64 / 2.) }
        // o balde fica equilibrado entre as orelhas
        let x = self.x.round(); blit(c, &im.frente, x - 11., G + 2. - im.frente.height() as f64); let by = G - 34.; let larg = |i: i32| 11. - (i as f64 * 0.42).round(); ret(c, 0xf6f6f6, x - 13., by - 1., 26., 4.); for i in 0..17 { let l = larg(i) + 1.; ret(c, 0xf6f6f6, x - l, by + i as f64, l * 2., 2.) } ret(c, 0x131316, x - 12., by, 24., 2.); for i in 2..17 { let l = larg(i); ret(c, if self.flash > 0. { cor(b'V') } else if i == 6 || i == 12 { 0x4a4a52 } else { 0x8d8d95 }, x - l, by + i as f64, l * 2., 1.) } ret(c, 0xd4d4da, x - 7., by + 3., 2., 8.);
    }
}
// ---------- 3. Fix Rally ----------
struct Rally { f: [f64; 3], x: f64, y: f64, a: f64, vx: f64, vy: f64, w: f64, max: f64, tempo: f64, t: f64, giro: f64, rodas: [f64; 2], bat: Vec<f64>, pb: f64, passo_b: f64, cam: f64, ganho: f64, neve: Vec<[f64; 5]>, motivo: &'static str }
impl Rally {
    fn novo() -> Self { Rally { f: [rnd(0., 6.), rnd(0., 6.), rnd(0., 6.)], x: 90., y: 118., a: 0., vx: 0., vy: 0., w: 0., max: 0., tempo: 20., t: 0., giro: 0., rodas: [9., 9.], bat: vec![], pb: 420., passo_b: 420., cam: 0., ganho: 0., neve: vec![], motivo: "" } }
    /// os morros começam baixinhos e vão crescendo
    fn chao(&self, x: f64) -> f64 { let k = ((x - 170.) / 260.).clamp(0., 1.) * (0.42 + x.max(0.) / 7000.).min(1.22); 140. - k * (27. * (x / 97. + self.f[0]).sin() + 15. * (x / 45. + self.f[1]).sin() + 4.5 * (x / 20. + self.f[2]).sin()) }
    /// altura, direção pra fora do chão e inclinação
    fn solo(&self, x: f64) -> (f64, f64, f64, f64) { let d = (self.chao(x + 1.) - self.chao(x - 1.)) / 2.; let m = 1f64.hypot(d); (self.chao(x), d / m, -1. / m, m) }
    fn passo(&mut self, dt: f64, e: &Entra) -> bool {
        let h = dt / 6.; let g = e.dir;
        for _ in 0..6 {
            let (c, n) = (self.a.cos(), self.a.sin()); let (mut fx, mut fy, mut tq, mut toca) = (-self.vx * 0.1, 430., 0., 0); let vel = |s: &Self, px: f64, py: f64| (s.vx - s.w * (py - s.y), s.vy + s.w * (px - s.x));
            for (q, lx) in [-12., 12.].into_iter().enumerate() {
                let (wx, wy) = (self.x + lx * c - 11. * n, self.y + lx * n + 11. * c); let (ky, nx, ny, m) = self.solo(wx); let pen = (wy + 6. - ky) / m; self.rodas[q] += (if pen > 0. { (11. - pen).max(3.) } else { 11. } - self.rodas[q]) * (h * 60.).min(1.); if pen <= 0. { continue } toca += 1;
                let (vx, vy) = vel(self, wx, wy); let vn = vx * nx + vy * ny; let (tx, ty) = (-ny, nx); let vt = vx * tx + vy * ty; let p = (pen * 62. + if pen > 8. { (pen - 8.) * 320. } else { 0. } - vn * 4.6).max(0.);
                let t = if g > 0. { 330. * (1. - vt / 235.) } else if g < 0. { if vt > 5. { -300. } else { -170. * (1. + vt / 80.) } } else { -vt * 0.45 }; let t = t.clamp(-p * 1.25, p * 1.25);
                for (fx2, fy2, braco) in [(nx * p, ny * p, 1.), (tx * t, ty * t, 0.3)] { fx += fx2; fy += fy2; tq += (wx - self.x) * fy2 - (wy - self.y) * fx2 * braco } if g > 0. && rnd(0., 1.) < h * 22. { self.neve.push([wx, ky, -rnd(20., 70.), -rnd(20., 70.), 0.5]) }
            }
            for (lx, ly) in [(-18., 3.), (18., 3.), (-17., -4.), (17., -4.)] { let (px, py) = (self.x + lx * c - ly * n, self.y + lx * n + ly * c); let (ky, nx, ny, m) = self.solo(px); let pen = (py - ky) / m; if pen > 0. { let (vx, vy) = vel(self, px, py); let p = (pen * 260. - (vx * nx + vy * ny) * 7.).max(0.); let (x, y) = (nx * p - vx * 0.6, ny * p); fx += x; fy += y; tq += (px - self.x) * y - (py - self.y) * x } }
            if toca < 2 { tq -= g * 165. * if toca > 0 { 5. } else { 7.2 } } self.vx += fx * h; self.vy += fy * h; self.w += (tq / 165. - self.w * 0.9) * h; self.x += self.vx * h; self.y += self.vy * h; self.a += self.w * h; if self.x < 30. { self.x = 30.; self.vx = self.vx.max(0.) }
            if self.y - 11. * c + 3. > self.chao(self.x + 11. * n) { self.motivo = "Capotou. "; return true } // a cabeça do Fix encostou no chão
        }
        self.t += dt; self.giro += self.vx * dt / 6.; self.max = self.max.max(self.x - 90.); self.ganho = (self.ganho - dt).max(0.); self.cam += (self.y - 112. - self.cam) * (dt * 7.).min(1.); while self.pb < self.x + W { self.bat.push(self.pb); self.pb += self.passo_b * rnd(0.9, 1.1); self.passo_b = (self.passo_b + 38.).min(960.) }
        let pegou = self.bat.iter().position(|b| (b - self.x).hypot(self.chao(*b) - 17. - self.y) < 23.); if let Some(i) = pegou { self.bat.remove(i); self.tempo = (self.tempo + 6.).min(30.); self.ganho = 1. } let x = self.x; self.bat.retain(|b| *b > x - 200.); for f in &mut self.neve { f[4] -= dt; f[0] += f[2] * dt; f[1] += f[3] * dt; f[3] += 260. * dt } self.neve.retain(|f| f[4] > 0.);
        self.tempo -= dt; if self.tempo <= 0. { self.tempo = 0.; self.motivo = "Acabou a bateria. "; return true } false
    }
    fn desenha(&self, c: &Context, im: &Img, k: f64) {
        let (ox, oy) = (self.x - 96., self.cam); ceu(c, k); duna(c, ox * 0.12, 120. - oy * 0.15, 12., 50., 0xa2a2a8); let o = ox * 0.35; let i0 = (o / 17.).floor() as i32 - 1; for i in i0..i0 + 22 { let i = i as f64; let v = fixo(i, 91.7); let s = &im.floresta[(v * 3.) as usize]; blit(c, s, i * 17. - o + v * 9., 158. - s.height() as f64 - oy * 0.175 + v * 5.) } ret(c, 0xc4c4c9, 0., (155. - oy * 0.17).round(), W, H);
        let n0 = (ox / 46.).floor() as i32 - 1; for i in n0.max(1)..n0 + 10 { let v = fixo(i as f64, 57.3); if v < 0.62 { let s = &im.pinheiro[1 + (v * 5.) as usize % 2]; let x = i as f64 * 46. + v * 30.; blit(c, s, x - ox - s.width() as f64 / 2., self.chao(x) - oy - s.height() as f64 + 3.) } }
        let topo: Vec<f64> = (0..160).map(|i| (self.chao(i as f64 * 2. + ox) - oy).round()).collect(); for (cor, dy, alt) in [(0xe2e2e6, 9., H), (0xfafafa, 2., 7.), (0x131316, 0., 2.)] { tinta(c, cor); for (i, y) in topo.iter().enumerate() { c.rectangle(i as f64 * 2., y + dy, 2., alt) } let _ = c.fill(); }
        let mut i = (ox / 23.).floor(); while i < (ox + W) / 23. { ret(c, 0xc6c6cc, (i * 23. - ox).round(), (self.chao(i * 23.) - oy + 16. + fixo(i, 33.1) * 40.).round(), 6., 1.); i += 1. } for b in &self.bat { blit(c, &im.moeda, b - ox - 7., self.chao(*b) - oy - 24. + (self.t * 5. + b).sin() * 2.) } for f in &self.neve { ret(c, 0xffffff, (f[0] - ox).round(), (f[1] - oy).round(), 2., 2.) }
        let _ = c.save(); c.translate((self.x - ox).round(), (self.y - oy).round()); c.rotate(self.a); for i in 0..6 { let i = i as f64; let y = (-6. + (self.t * 14. - i * 0.9).sin() * i * 0.45).round(); ret(c, 0xf6f6f6, -7. - i * 3., y - 1., 3., 5.); ret(c, 0xa9a9b0, -7. - i * 3., y, 3., 3.) }
        blit(c, &im.carro, -20., -17.); for (q, lx) in [-12., 12.].into_iter().enumerate() { let _ = c.save(); c.translate(lx, self.rodas[q]); c.rotate(self.giro - self.a); blit(c, &im.roda, -7., -7.); let _ = c.restore(); } let _ = c.restore();
        // a bateria é o tempo que falta
        let v = self.tempo / 30.; ret(c, 0x131316, 10., 10., 84., 12.); ret(c, 0x131316, 94., 13., 3., 6.); ret(c, 0x4a4a52, 12., 12., 80., 8.); ret(c, if self.tempo < 5. && self.t % 0.4 < 0.2 { 0xffffff } else { cor(b'V') }, 12., 12., (80. * v).round(), 8.); if self.ganho > 0. { ret(c, 0xffffff, 12. + (80. * v).round() - 3., 12., 3., 8.) }
    }
}

// ---------- a janelinha ----------
enum J { R(Runner), C(Catch), L(Rally) }
/// (código, nome, como joga)
const TRES: [(&str, &str, &str); 3] = [("runner", "Fix Runner", "Espaço pula os pinheiros. Seta pra baixo abaixa das adagas."), ("catch", "Catch", "Setas ou mouse. Pega os peixes e as bolas verdes, foge das botas."), ("rally", "Fix Rally", "Segura a seta da direita pra acelerar. As baterias dão mais tempo.")];
#[derive(PartialEq, Clone, Copy)] enum Modo { Pronto, Joga, Fim }
pub struct Jogo { pub caixa: gtk::Box, area: gtk::DrawingArea, av: gtk::Box, a1: gtk::Label, a2: gtk::Label, pts: gtk::Label, rec: gtk::Label, dica: gtk::Label, bots: RefCell<Vec<gtk::Button>>, qual: Cell<usize>, j: RefCell<J>, modo: Cell<Modo>, e: RefCell<Entra>, teclas: RefCell<Vec<u32>>, fim: Cell<i64>, im: Img, r: RefCell<BTreeMap<String, i64>>, pub quanto: Cell<f64> }
fn novo(i: usize) -> J { match i { 0 => J::R(Runner::novo()), 1 => J::C(Catch::novo()), _ => J::L(Rally::novo()) } }
impl Jogo {
    pub fn novo() -> Rc<Self> {
        let caixa = pilha(10); let abas = lado(8); let area = gtk::DrawingArea::new(); area.set_size_request(480, 300); area.set_can_focus(true); area.set_hexpand(true); area.set_vexpand(true); area.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::POINTER_MOTION_MASK); if let Some(a) = area.accessible() { a.set_name("Tela do joguinho") }
        let av = classe(pilha(4), "lite card"); av.set_halign(gtk::Align::Center); av.set_valign(gtk::Align::Center); let (a1, a2) = (txt("", "tit"), txt("", "")); for x in [&a1, &a2] { x.set_xalign(0.5); av.pack_start(x, false, false, 0) } av.set_no_show_all(true); a1.show(); a2.show(); av.show(); let cima = gtk::Overlay::new(); cima.add(&area); cima.add_overlay(&av); cima.set_overlay_pass_through(&av, true);
        let topo = lado(8); let (pts, rec, dica) = (txt("", "forte"), txt("", "dim"), par("", "dim peq")); topo.pack_start(&pts, true, true, 0); topo.pack_end(&rec, false, false, 0); caixa.pack_start(&abas, false, false, 0); caixa.pack_start(&topo, false, false, 0); caixa.pack_start(&cima, true, true, 0); caixa.pack_start(&dica, false, false, 0);
        let r = std::fs::read_to_string(Self::arq()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default(); let s = Rc::new(Jogo { caixa, area: area.clone(), av, a1, a2, pts, rec, dica, bots: Default::default(), qual: Cell::new(0), j: RefCell::new(novo(0)), modo: Cell::new(Modo::Pronto), e: Default::default(), teclas: Default::default(), fim: Cell::new(0), im: Img::nova(), r: RefCell::new(r), quanto: Cell::new(0.35) });
        for (i, t) in TRES.iter().enumerate() { let q = Rc::downgrade(&s); let b = bot(t.1, "btn", move |_| if let Some(s) = q.upgrade() { s.escolhe(i) }); b.set_can_focus(false); abas.pack_start(&b, true, true, 0); s.bots.borrow_mut().push(b) }
        let q = Rc::downgrade(&s); area.connect_draw(move |a, c| { let Some(s) = q.upgrade() else { return Propagation::Proceed }; let (w, h) = (a.allocated_width() as f64, a.allocated_height() as f64); let t = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap(); { let c = Context::new(&t).unwrap(); c.set_antialias(Antialias::None); let k = s.quanto.get().clamp(0., 1.); match &*s.j.borrow() { J::R(j) => j.desenha(&c, &s.im, k), J::C(j) => j.desenha(&c, &s.im, k), J::L(j) => j.desenha(&c, &s.im, k) } } let k = (w / W).min(h / H); let (x, y) = (((w - W * k) / 2.).round(), ((h - H * k) / 2.).round()); redondo(c, x, y, W * k, H * k, 10.); c.clip(); c.translate(x, y); c.scale(k, k); let _ = c.set_source_surface(&t, 0., 0.); c.source().set_filter(Filter::Nearest); let _ = c.paint(); Propagation::Proceed });
        let px = |a: &gtk::DrawingArea, x: f64| { let (w, h) = (a.allocated_width() as f64, a.allocated_height() as f64); let k = (w / W).min(h / H); (x - (w - W * k) / 2.) / k };
        let q = Rc::downgrade(&s); area.connect_button_press_event(move |a, v| { a.grab_focus(); let Some(s) = q.upgrade() else { return Propagation::Stop }; if v.event_type() != gdk::EventType::ButtonPress || v.button() != 1 { return Propagation::Stop } let n = s.comeca(); let x = px(a, v.position().0); let mut e = s.e.borrow_mut(); match s.qual.get() { 2 => e.dir = if x < W * 0.4 { -1. } else { 1. }, 1 => e.alvo = Some(x), _ => if !n { e.acao = true } } Propagation::Stop });
        let q = Rc::downgrade(&s); area.connect_motion_notify_event(move |a, v| { if let Some(s) = q.upgrade() { if s.modo.get() == Modo::Joga && s.qual.get() == 1 { s.e.borrow_mut().alvo = Some(px(a, v.position().0)) } } Propagation::Proceed }); let q = Rc::downgrade(&s); area.connect_button_release_event(move |_, _| { if let Some(s) = q.upgrade() { if s.qual.get() == 2 { s.e.borrow_mut().dir = 0. } } Propagation::Stop });
        let q = Rc::downgrade(&s); area.connect_focus_out_event(move |_, _| { if let Some(s) = q.upgrade() { s.teclas.borrow_mut().clear(); *s.e.borrow_mut() = Entra::default() } Propagation::Proceed }); for solta in [false, true] { let q = Rc::downgrade(&s); let f = move |_: &gtk::DrawingArea, v: &gdk::EventKey| q.upgrade().map_or(Propagation::Proceed, |s| s.tecla(v, solta)); if solta { area.connect_key_release_event(f); } else { area.connect_key_press_event(f); } }
        s.escolhe((glib::random_int() % 3) as usize); s
    }
    pub fn menor(&self) { self.area.set_size_request(400, 250) }
    pub fn foco(&self) { self.area.grab_focus() }
    fn arq() -> std::path::PathBuf { conf::pasta().join("joguinhos.json") }
    fn aviso(&self, a: &str, b: &str) { self.av.set_visible(!a.is_empty()); self.a1.set_text(a); self.a2.set_text(b) }
    fn placar(&self) -> i64 { match &*self.j.borrow() { J::R(j) => j.p as i64, J::C(j) => j.p, J::L(j) => (j.max / 10.).max(0.) as i64 } }
    fn conta(&self) { let i = self.qual.get(); let m = if i == 2 { " m" } else { "" }; let p = self.placar(); let t = match &*self.j.borrow() { J::L(j) => format!("{p} m, faltam {:.0} s", j.tempo.ceil()), _ => format!("Pontos: {p}") }; if self.pts.text() != t { self.pts.set_text(&t) } let r = format!("Recorde: {}{m}", self.r.borrow().get(TRES[i].0).unwrap_or(&0)); if self.rec.text() != r { self.rec.set_text(&r) } }
    pub fn escolhe(&self, i: usize) { self.qual.set(i); *self.j.borrow_mut() = novo(i); self.modo.set(Modo::Pronto); *self.e.borrow_mut() = Entra::default(); self.teclas.borrow_mut().clear(); for (k, b) in self.bots.borrow().iter().enumerate() { liga(b, "on", k == i) } self.dica.set_text(TRES[i].2); self.aviso(TRES[i].1, "Aperta espaço ou clica pra começar"); self.conta(); self.area.queue_draw(); self.area.grab_focus() }
    /// diz se foi este toque que começou a partida
    fn comeca(self: &Rc<Self>) -> bool {
        if self.modo.get() == Modo::Joga { return false } if self.modo.get() == Modo::Fim && glib::monotonic_time() - self.fim.get() < 450_000 { return true } *self.j.borrow_mut() = novo(self.qual.get()); self.modo.set(Modo::Joga); *self.e.borrow_mut() = Entra::default(); self.aviso("", ""); let (q, ult) = (Rc::downgrade(self), Cell::new(0i64));
        self.area.add_tick_callback(move |_, r| { let Some(s) = q.upgrade() else { return glib::ControlFlow::Break }; if s.modo.get() != Modo::Joga { return glib::ControlFlow::Break } let t = r.frame_time(); let dt = if ult.get() == 0 { 0. } else { ((t - ult.get()) as f64 / 1e6).min(0.04) }; ult.set(t); s.quadro(dt); if s.modo.get() == Modo::Joga { glib::ControlFlow::Continue } else { glib::ControlFlow::Break } }); true
    }
    fn quadro(&self, dt: f64) {
        let perdeu = { let mut e = self.e.borrow_mut(); let pulo = e.acao; let r = match &mut *self.j.borrow_mut() { J::R(j) => j.passo(dt, &mut e, &self.im), J::C(j) => j.passo(dt, &e), J::L(j) => j.passo(dt, &e) }; if pulo && self.qual.get() != 0 { e.acao = false } r };
        if perdeu { self.modo.set(Modo::Fim); self.fim.set(glib::monotonic_time()); let (p, i) = (self.placar(), self.qual.get()); let novo = p > *self.r.borrow().get(TRES[i].0).unwrap_or(&0); if novo { self.r.borrow_mut().insert(TRES[i].0.into(), p); if let Ok(t) = serde_json::to_string(&*self.r.borrow()) { let _ = std::fs::write(Self::arq(), t); } } let m = match &*self.j.borrow() { J::L(j) => j.motivo, _ => "" }; let u = if i == 2 { " m" } else { "" }; self.aviso(&if novo { format!("Novo recorde: {p}{u}") } else { format!("Fez {p}{u}") }, &format!("{m}Espaço joga de novo")) } self.conta(); self.area.queue_draw();
    }
    fn tecla(self: &Rc<Self>, v: &gdk::EventKey, solta: bool) -> Propagation {
        use gdk::keys::constants as k; if v.state().intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::MOD1_MASK | gdk::ModifierType::SUPER_MASK) { return Propagation::Proceed } let t = v.keyval(); let (pula, desce, esq, dir) = (t == k::space || t == k::Up || t == k::w, t == k::Down || t == k::s, t == k::Left || t == k::a, t == k::Right || t == k::d); if !(pula || desce || esq || dir) { return Propagation::Proceed } let n = if pula { 0 } else if desce { 1 } else if esq { 2 } else { 3 };
        let mut novo = false; { let mut ts = self.teclas.borrow_mut(); if solta { ts.retain(|x| *x != n) } else if !ts.contains(&n) { ts.push(n); novo = true } } if novo && self.modo.get() != Modo::Joga { if pula || (self.qual.get() == 2 && dir) { self.comeca(); } } else if novo && pula { self.e.borrow_mut().acao = true }
        let ts = self.teclas.borrow().clone(); let tem = |x: u32| ts.contains(&x); let mut e = self.e.borrow_mut(); e.baixo = tem(1); e.dir = (tem(3) || (self.qual.get() == 2 && tem(0))) as i32 as f64 - tem(2) as i32 as f64; if e.dir != 0. { e.alvo = None } Propagation::Stop
    }
}
/// `lite joguinhos`: os três numa janela, sem baixar nada
pub fn roda_app() -> glib::ExitCode { use gtk::gio; glib::set_prgname(Some("io.github.litedimension.Joguinhos")); let app = gtk::Application::new(Some("io.github.litedimension.Joguinhos"), gio::ApplicationFlags::empty()); app.connect_activate(|app| { if let Some(w) = app.active_window() { return w.present() } crate::casa::comeca(); crate::hello::olha_visual(); let (w, c) = crate::hello::janela(app, "Joguinhos do Fix", "lite-fix", 760, 640); let j = Jogo::novo(); j.caixa.set_border_width(14); c.pack_start(&j.caixa, true, true, 0); w.show_all(); j.area.grab_focus(); w.connect_destroy(move |_| { let _ = &j; }); }); app.run_with_args::<&str>(&[]) }
