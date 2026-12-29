//! Rede pelo NetworkManager, conversando direto com ele (a senha do Wi-Fi não passa por linha de comando).
use gtk::{gio::{self, DBusCallFlags as F, DBusConnection as Con}, glib::{self, prelude::*, Variant, VariantDict}};
use std::{cell::RefCell, collections::HashMap, time::Duration};
const NM: &str = "org.freedesktop.NetworkManager"; const RAIZ: &str = "/org/freedesktop/NetworkManager";
#[derive(Clone, Default, PartialEq, Debug)] pub struct Rede { pub tem_wifi: bool, pub wifi: bool, pub tipo: &'static str, pub nome: String }
#[derive(Clone, Debug)] pub struct Ponto { pub nome: String, pub sinal: u8, pub fechada: bool, pub ligada: bool, pub ap: String, pub dev: String, pub salva: Option<String>, pub wpa3: bool }
thread_local! { static R: RefCell<Rede> = RefCell::new(Rede::default()); }
pub fn agora() -> Rede { R.with(|r| r.borrow().clone()) }
async fn bus() -> Option<Con> { gio::bus_get_future(gio::BusType::System).await.ok() }
pub async fn tudo(c: &Con, dono: &str, p: &str, i: &str) -> Option<VariantDict> { c.call_future(Some(dono), p, "org.freedesktop.DBus.Properties", "GetAll", Some(&(i,).to_variant()), None, F::NONE, 3000).await.ok().map(|r| VariantDict::new(Some(&r.child_value(0)))) }
fn caminho(d: &VariantDict, k: &str) -> String { d.lookup_value(k, None).and_then(|v| v.str().map(String::from)).unwrap_or_default() }
fn caminhos(d: &VariantDict, k: &str) -> Vec<String> { d.lookup_value(k, None).map(|v| v.iter().filter_map(|x| x.str().map(String::from)).collect()).unwrap_or_default() }

pub async fn le() -> Option<Rede> {
    let c = bus().await?; let d = tudo(&c, NM, RAIZ, NM).await?; let mut r = Rede { wifi: d.lookup::<bool>("WirelessEnabled").ok().flatten().unwrap_or(false), ..Default::default() };
    for p in caminhos(&d, "Devices") { if let Some(x) = tudo(&c, NM, &p, "org.freedesktop.NetworkManager.Device").await { if x.lookup::<u32>("DeviceType").ok().flatten() == Some(2) { r.tem_wifi = true } } }
    let a = caminho(&d, "PrimaryConnection"); if a.len() > 1 { if let Some(x) = tudo(&c, NM, &a, "org.freedesktop.NetworkManager.Connection.Active").await { r.nome = x.lookup::<String>("Id").ok().flatten().unwrap_or_default(); r.tipo = if x.lookup::<String>("Type").ok().flatten().is_some_and(|t| t.contains("wireless")) { "wifi" } else { r.nome = "Cabo".into(); "cabo" } } } Some(r)
}
fn atualiza() { glib::MainContext::default().spawn_local(async { if let Some(r) = le().await { if R.with(|x| x.replace(r.clone())) != r { crate::barra::botao(); crate::painel::refaz() } } }); }
/// o NetworkManager avisa quando muda; ninguém fica perguntando
pub fn vigia() {
    atualiza(); glib::MainContext::default().spawn_local(async { let Some(c) = bus().await else { return }; let n = std::rc::Rc::new(std::cell::Cell::new(false));
        std::mem::forget(c.signal_subscribe(Some(NM), Some("org.freedesktop.DBus.Properties"), Some("PropertiesChanged"), Some(RAIZ), None, gio::DBusSignalFlags::NONE, move |_, _, _, _, _, _| { if n.replace(true) { return } let n = n.clone(); glib::timeout_add_local_once(Duration::from_millis(300), move || { n.set(false); atualiza() }); })); });
}
pub fn poe_wifi(on: bool) { glib::MainContext::default().spawn_local(async move { if let Some(c) = bus().await { let _ = c.call_future(Some(NM), RAIZ, "org.freedesktop.DBus.Properties", "Set", Some(&(NM, "WirelessEnabled", on.to_variant()).to_variant()), None, F::NONE, 5000).await; atualiza() } }); }

pub async fn lista(procura: bool) -> Vec<Ponto> {
    let mut l: HashMap<String, Ponto> = HashMap::new(); let Some(c) = bus().await else { return vec![] }; let Some(d) = tudo(&c, NM, RAIZ, NM).await else { return vec![] };
    for dev in caminhos(&d, "Devices") {
        let Some(x) = tudo(&c, NM, &dev, "org.freedesktop.NetworkManager.Device").await else { continue }; if x.lookup::<u32>("DeviceType").ok().flatten() != Some(2) { continue }
        if procura { let v = HashMap::<String, Variant>::new(); let _ = c.call_future(Some(NM), &dev, "org.freedesktop.NetworkManager.Device.Wireless", "RequestScan", Some(&(v,).to_variant()), None, F::NONE, 5000).await; glib::timeout_future(Duration::from_millis(2500)).await }
        let mut salvas = HashMap::new(); for s in caminhos(&x, "AvailableConnections") { if let Ok(r) = c.call_future(Some(NM), &s, "org.freedesktop.NetworkManager.Settings.Connection", "GetSettings", None, None, F::NONE, 3000).await { let m: Option<HashMap<String, HashMap<String, Variant>>> = r.child_value(0).get(); if let Some(n) = m.and_then(|m| m.get("802-11-wireless").and_then(|w| w.get("ssid")).and_then(|v| v.get::<Vec<u8>>())) { salvas.insert(String::from_utf8_lossy(&n).to_string(), s); } } }
        let Some(w) = tudo(&c, NM, &dev, "org.freedesktop.NetworkManager.Device.Wireless").await else { continue }; let at = caminho(&w, "ActiveAccessPoint");
        for ap in caminhos(&w, "AccessPoints") { let Some(a) = tudo(&c, NM, &ap, "org.freedesktop.NetworkManager.AccessPoint").await else { continue }; let nome = String::from_utf8_lossy(&a.lookup::<Vec<u8>>("Ssid").ok().flatten().unwrap_or_default()).to_string(); if nome.is_empty() { continue } let u = |k: &str| a.lookup::<u32>(k).ok().flatten().unwrap_or(0); let sinal = a.lookup::<u8>("Strength").ok().flatten().unwrap_or(0); let rsn = u("RsnFlags");
            let p = Ponto { ligada: ap == at, sinal, fechada: rsn | u("WpaFlags") != 0 || u("Flags") & 1 != 0, wpa3: rsn & 0x400 != 0 && rsn & 0x100 == 0, ap, dev: dev.clone(), salva: salvas.get(&nome).cloned(), nome: nome.clone() }; if l.get(&nome).map_or(true, |q| p.ligada || (!q.ligada && p.sinal > q.sinal)) { l.insert(nome, p); } }
    }
    let mut l: Vec<_> = l.into_values().collect(); l.sort_by_key(|p| (!p.ligada, p.salva.is_none(), std::cmp::Reverse(p.sinal))); l
}
fn obj(p: &str) -> glib::variant::ObjectPath { glib::variant::ObjectPath::try_from(p.to_string()).unwrap_or_else(|_| glib::variant::ObjectPath::try_from("/".to_string()).unwrap()) }
/// tenta conectar; devolve o que deu errado em português
pub async fn conecta(p: Ponto, senha: Option<String>) -> Result<(), &'static str> {
    let c = bus().await.ok_or("Sem o NetworkManager")?; let (ativa, nova) = if let (Some(s), None) = (&p.salva, &senha) { let r = c.call_future(Some(NM), RAIZ, NM, "ActivateConnection", Some(&(obj(s), obj(&p.dev), obj(&p.ap)).to_variant()), None, F::NONE, 10000).await.map_err(|_| "O NetworkManager recusou")?; (r.child_value(0).str().unwrap_or("").to_string(), None) }
    else { let mut m: HashMap<String, HashMap<String, Variant>> = HashMap::new(); if let Some(s) = &senha { m.insert("802-11-wireless-security".into(), HashMap::from([("key-mgmt".into(), if p.wpa3 { "sae" } else { "wpa-psk" }.to_variant()), ("psk".into(), s.to_variant())])); } if let (Some(s), Some(_)) = (&p.salva, &senha) { let _ = c.call_future(Some(NM), s, "org.freedesktop.NetworkManager.Settings.Connection", "Delete", None, None, F::NONE, 5000).await; } let r = c.call_future(Some(NM), RAIZ, NM, "AddAndActivateConnection", Some(&(m, obj(&p.dev), obj(&p.ap)).to_variant()), None, F::NONE, 10000).await.map_err(|_| "Essa senha não serve: confere o tamanho dela")?; (r.child_value(1).str().unwrap_or("").to_string(), r.child_value(0).str().map(String::from)) };
    for _ in 0..100 { glib::timeout_future(Duration::from_millis(300)).await; match tudo(&c, NM, &ativa, "org.freedesktop.NetworkManager.Connection.Active").await.and_then(|d| d.lookup::<u32>("State").ok().flatten()) { Some(2) => { atualiza(); return Ok(()) } Some(1) | Some(0) => {} _ => break } }
    if let Some(n) = nova { let _ = c.call_future(Some(NM), &n, "org.freedesktop.NetworkManager.Settings.Connection", "Delete", None, None, F::NONE, 5000).await; } Err(if senha.is_some() { "Não conectou. Confere a senha" } else { "Não conectou" })
}
pub async fn desliga(p: Ponto) { if let Some(c) = bus().await { let _ = c.call_future(Some(NM), &p.dev, "org.freedesktop.NetworkManager.Device", "Disconnect", None, None, F::NONE, 8000).await; atualiza() } }
