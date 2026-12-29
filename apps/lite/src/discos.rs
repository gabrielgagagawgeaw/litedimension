//! Pendrive, celular e HD: monta sozinho quando conecta e avisa, com botão pra abrir e pra tirar.
use crate::avisos;
use gtk::{gio::{self, prelude::*}, glib};
use std::rc::Rc;
thread_local! { static M: gio::VolumeMonitor = gio::VolumeMonitor::get(); }
fn abre(m: &gio::Mount) { let _ = std::process::Command::new("xdg-open").arg(m.root().uri().as_str()).spawn(); }
fn tira(m: &gio::Mount) { let n = m.name().to_string(); let diz = move |ok: bool| if ok { avisos::manda("Pode tirar", &format!("{n} já pode ser desconectado."), "drive-removable-media") } else { avisos::manda("Ainda em uso", &format!("Fecha o que está usando {n} e tenta de novo."), "dialog-warning") }; if m.can_eject() { m.eject_with_operation(gio::MountUnmountFlags::NONE, gio::MountOperation::NONE, gio::Cancellable::NONE, move |r| diz(r.is_ok())) } else { m.unmount_with_operation(gio::MountUnmountFlags::NONE, gio::MountOperation::NONE, gio::Cancellable::NONE, move |r| diz(r.is_ok())) } }
pub fn vigia() {
    M.with(|m| { m.connect_volume_added(|_, v| { if v.get_mount().is_none() && v.can_mount() && v.should_automount() { let v2 = v.clone(); glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || v2.clone().mount(gio::MountMountFlags::NONE, gio::MountOperation::NONE, gio::Cancellable::NONE, |_| {})); } });
        m.connect_mount_added(|_, m| { if m.volume().is_none() || m.is_shadowed() { return } let (a, b) = (m.clone(), m.clone()); let ab: Rc<dyn Fn()> = Rc::new(move || abre(&a)); avisos::manda_com(&m.name(), "Conectado e pronto pra usar.", "drive-removable-media", vec![("Abrir", ab), ("Tirar com segurança", Rc::new(move || tira(&b)))]) }); });
}
