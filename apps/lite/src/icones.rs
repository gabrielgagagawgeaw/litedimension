//! Ícone oficial de cada app, buscado na hora no Flathub (ou no projeto do próprio app) e guardado na conta da pessoa.
//! Nenhuma arte dessas vai dentro da ISO: aqui só tem a lista de qual pacote usa qual ícone (`icones.txt`).
use crate::ui::*;
use gtk::{gio, glib, prelude::*};
use std::{collections::HashSet, path::PathBuf, process::Command, sync::{Condvar, Mutex}};
const LISTA: &str = include_str!("icones.txt");
/// quantos baixam ao mesmo tempo, e os que não existem (não pergunta de novo até fechar a janela)
static VAGAS: (Mutex<u32>, Condvar) = (Mutex::new(6), Condvar::new()); static NAO: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// código do Flathub, ou o endereço no projeto do app. O AUR fica sem: ícone oficial em pacote que ninguém conferiu passa confiança errada
fn onde(fonte: &str, id: &str) -> Option<String> { let p = id.split(' ').next()?; match fonte { "flathub" => Some(p.to_string()), "pacman" => LISTA.lines().filter_map(|l| l.split_once(' ')).find(|l| l.0 == p).map(|l| l.1.to_string()), _ => None } }
fn arq(o: &str) -> PathBuf { let n = o.strip_prefix("https://").map_or_else(|| format!("{o}.png"), |u| u.replace(|c: char| !c.is_ascii_alphanumeric() && c != '.', "_")); glib::user_cache_dir().join("litedimension/icones").join(n) }
fn serve(b: &[u8]) -> bool { b.starts_with(b"\x89PNG") || { let t = String::from_utf8_lossy(&b[..b.len().min(600)]); t.contains("<svg") } }
fn baixa(o: &str) -> Option<PathBuf> {
    let p = arq(o); if p.exists() { return Some(p) } if NAO.lock().ok()?.as_ref().is_some_and(|n| n.contains(o)) || o.contains("..") || !o.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:/".contains(c)) { return None }
    { let mut v = VAGAS.0.lock().ok()?; while *v == 0 { v = VAGAS.1.wait(v).ok()? } *v -= 1 }
    let r = (|| { std::fs::create_dir_all(p.parent()?).ok()?; let u = if o.starts_with("https://") { vec![o.to_string()] } else { ["128x128", "64x64"].iter().map(|t| format!("https://dl.flathub.org/repo/appstream/x86_64/icons/{t}/{o}.png")).collect() };
        for u in u { let s = Command::new("curl").args(["-sf", "-m", "20", "--proto", "=https", "--max-filesize", "600000", &u]).output().ok()?; if s.status.success() && serve(&s.stdout) { let t = p.with_extension(format!("tmp{}", glib::random_int())); std::fs::write(&t, &s.stdout).ok()?; std::fs::rename(&t, &p).ok()?; return Some(p.clone()) } if s.status.code() == Some(22) { continue } return None } // 22: não existe; o resto é internet
        NAO.lock().ok()?.get_or_insert_with(HashSet::new).insert(o.to_string()); None })();
    if let Ok(mut v) = VAGAS.0.lock() { *v += 1 } VAGAS.1.notify_one(); r
}
fn figura(p: &std::path::Path, tam: i32, esc: i32) -> Option<gtk::Image> { let b = gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(p, tam * esc, tam * esc, true).ok()?; let i = gtk::Image::new(); i.set_from_surface(b.create_surface(esc, None::<&gtk::gdk::Window>).as_ref()); i.set_size_request(tam, tam); Some(i) }
/// a letra aparece na hora e dá lugar ao ícone quando ele chega
pub fn poe(nome: &str, fonte: &str, id: &str, tam: i32) -> gtk::Box {
    let c = pilha(0); c.set_size_request(tam, tam); c.set_valign(gtk::Align::Center); c.set_halign(gtk::Align::Center); let esc = c.scale_factor(); let o = onde(fonte, id); if let Some(i) = o.as_deref().map(arq).filter(|p| p.exists()).and_then(|p| figura(&p, tam, esc)) { c.pack_start(&i, true, true, 0); return c }
    let e = classe(gtk::Label::new(Some(&nome.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string())), "letra"); e.set_size_request(tam, tam); c.pack_start(&e, true, true, 0);
    if let Some(o) = o { let q = c.downgrade(); glib::MainContext::default().spawn_local(async move { let Ok(Some(p)) = gio::spawn_blocking(move || baixa(&o)).await else { return }; if let (Some(c), Some(i)) = (q.upgrade(), figura(&p, tam, esc)) { limpa(&c); c.pack_start(&i, true, true, 0); i.show() } }); } c
}
