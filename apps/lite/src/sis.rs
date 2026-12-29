//! Números do PC, lidos direto do kernel (nada fica rodando pra isso).
use std::{cell::RefCell, fs, path::PathBuf};
fn le(p: &str) -> String { fs::read_to_string(p).unwrap_or_default() }
thread_local! { static ANTES: RefCell<(u64, u64)> = const { RefCell::new((0, 0)) }; static GPU: RefCell<Option<Gpu>> = const { RefCell::new(None) }; }
/// uso da CPU em % desde a última vez que perguntou
pub fn cpu() -> f64 { let t = le("/proc/stat"); let n: Vec<u64> = t.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect(); if n.len() < 5 { return 0. } let tot: u64 = n.iter().sum(); let par = n[3] + n[4]; ANTES.with(|a| { let (t0, p0) = *a.borrow(); *a.borrow_mut() = (tot, par); let d = tot.saturating_sub(t0); if t0 == 0 || d == 0 { 0. } else { 100. * (1. - par.saturating_sub(p0) as f64 / d as f64) } }).clamp(0., 100.) }
/// (usada, total) em MB
pub fn ram() -> (u64, u64) { let t = le("/proc/meminfo"); let v = |k: &str| t.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) / 1024; let tot = v("MemTotal:"); (tot.saturating_sub(v("MemAvailable:")), tot) }
/// (usado, total) em GB do disco onde a pasta está
pub fn disco(p: &str) -> (f64, f64) { let c = std::ffi::CString::new(p).unwrap(); let mut s: libc::statvfs = unsafe { std::mem::zeroed() }; if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 { return (0., 1.) } let b = s.f_frsize as f64 / 1e9; ((s.f_blocks - s.f_bfree) as f64 * b, (s.f_blocks as f64 * b).max(0.001)) }
pub fn gb(mb: u64) -> String { if mb < 1000 { format!("{mb} MB") } else { format!("{:.1} GB", mb as f64 / 1024.).replace('.', ",") } }
enum Gpu { Amd(PathBuf), Nv(Nv), Nada }
/// uso da placa de vídeo em %, se der pra saber
pub fn gpu() -> Option<f64> {
    GPU.with(|g| { let mut g = g.borrow_mut(); let g = g.get_or_insert_with(|| { for i in 0..8 { let p = PathBuf::from(format!("/sys/class/drm/card{i}/device/gpu_busy_percent")); if p.exists() { return Gpu::Amd(p) } } Nv::abre().map_or(Gpu::Nada, Gpu::Nv) });
        match g { Gpu::Amd(p) => fs::read_to_string(p).ok()?.trim().parse().ok(), Gpu::Nv(n) => n.uso(), Gpu::Nada => None } })
}
/// a NVIDIA só conta pela biblioteca dela, que pode nem existir: abre na hora em vez de depender dela
struct Nv { uso: unsafe extern "C" fn(*mut libc::c_void, *mut [u32; 2]) -> i32, dev: *mut libc::c_void }
impl Nv {
    fn abre() -> Option<Nv> { if !std::path::Path::new("/dev/nvidia0").exists() { return None } unsafe { let l = libc::dlopen(c"libnvidia-ml.so.1".as_ptr(), libc::RTLD_LAZY); if l.is_null() { return None } let s = |n: &std::ffi::CStr| { let p = libc::dlsym(l, n.as_ptr()); (!p.is_null()).then_some(p) };
        let ini: unsafe extern "C" fn() -> i32 = std::mem::transmute(s(c"nvmlInit_v2")?); let pega: unsafe extern "C" fn(u32, *mut *mut libc::c_void) -> i32 = std::mem::transmute(s(c"nvmlDeviceGetHandleByIndex_v2")?); let uso = std::mem::transmute::<*mut libc::c_void, unsafe extern "C" fn(*mut libc::c_void, *mut [u32; 2]) -> i32>(s(c"nvmlDeviceGetUtilizationRates")?); let mut dev = std::ptr::null_mut(); (ini() == 0 && pega(0, &mut dev) == 0).then_some(Nv { uso, dev }) } }
    fn uso(&self) -> Option<f64> { let mut v = [0u32; 2]; (unsafe { (self.uso)(self.dev, &mut v) } == 0).then_some(v[0] as f64) }
}
/// (carga %, na tomada) se tiver bateria
pub fn bateria() -> Option<(u32, bool)> { fs::read_dir("/sys/class/power_supply").ok()?.flatten().map(|e| e.path()).find(|p| le(&p.join("type").to_string_lossy()).trim() == "Battery" && le(&p.join("scope").to_string_lossy()).trim() != "Device").map(|p| (le(&p.join("capacity").to_string_lossy()).trim().parse().unwrap_or(0), le(&p.join("status").to_string_lossy()).trim() != "Discharging")) }
/// data e hora daqui
pub struct Agora { pub h: i32, pub m: i32, pub s: i32, pub dia: i32, pub mes: i32, pub ano: i32, pub sem: i32 }
pub fn agora() -> Agora { let d = gtk::glib::DateTime::now_local().unwrap(); Agora { h: d.hour(), m: d.minute(), s: d.second(), dia: d.day_of_month(), mes: d.month(), ano: d.year(), sem: d.day_of_week() % 7 } }
pub const MES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
pub const SEMANA: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];
pub fn ao_vivo() -> bool { std::path::Path::new("/run/archiso").exists() }
