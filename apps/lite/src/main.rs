//! lite: a mesa da Lite Dimension num programa só (barra, menu, painel rápido, avisos, wallpaper, widgets e Aparência).
//! `lite mesa` fica ligado; os outros comandos só mandam recado pra ele.
mod aparencia; mod atualiza; mod avisos; mod bandeja; mod barra; mod bt; mod casa; mod catalogo; mod conf; mod cor; mod discos; mod galeria; mod hello; mod icones; mod joguinhos; mod loja; mod lupa; mod menu; mod mesa; mod pacotes; mod painel; mod papel; mod rede; mod sis; mod som; mod tela; mod tema; mod ui; mod widgets; mod widgets2; mod x;
use gtk::{gio, glib, prelude::*};

const AJUDA: &str = "lite menu         abre o menu de apps\nlite painel       painel rápido (Wi-Fi, som, avisos)\nlite wallpapers   galeria de wallpapers\nlite aparencia    cores, fontes, barra, widgets e teclado\nlite energia      desligar, reiniciar, bloquear\nlite som +5|-5|mudo   volume\nlite brilho +10|-10   brilho da tela\nlite hello        boas-vindas (na ISO, instala o sistema)\nlite loja [nome]  Litestore\nlite atualiza     atualizações e voltar atrás\nlite joguinhos    os três joguinhos do Fix\nlite firewall     ver, ligar e abrir porta\nlite jogo         liga e desliga o modo jogo\nlite print [tela|janela|pedaco]\nlite trava        bloqueia a tela\nlite papel NOME   troca o wallpaper (lite papel lista, lite papel surpresa)\nlite visual NOME  troca o tema (lite visual lista)\nlite tema         reaplica o visual no sistema";

fn main() -> glib::ExitCode {
    let a: Vec<String> = std::env::args().collect(); let c = a.get(1).map(String::as_str).unwrap_or("");
    // na mesa Classic quem cuida disso é o próprio XFCE
    if std::env::var("LITE_MESA").is_ok_and(|m| m == "classic") { if let Some(x) = match c { "aparencia" => Some("xfce4-appearance-settings"), "wallpapers" => Some("xfdesktop-settings"), "energia" => Some("xfce4-session-logout"), "menu" => Some("xfce4-popup-whiskermenu"), _ => None } { ui::roda(x); return glib::ExitCode::SUCCESS } }
    match (c, a.get(2).map(String::as_str)) { ("papel", Some("lista")) => { for (k, n, _) in galeria::todos() { println!("{k:12} {n}") } return glib::ExitCode::SUCCESS } ("visual", Some("lista") | None) => { for t in conf::TEMAS { println!("{}", t.0) } return glib::ExitCode::SUCCESS }
        ("papel", _) if galeria::acha(&a[2..].join(" ")).is_none() => { eprintln!("não achei esse wallpaper. A lista: lite papel lista"); return glib::ExitCode::FAILURE }
        ("visual", _) if !conf::TEMAS.iter().any(|t| menu::sem_acento(t.0) == menu::sem_acento(&a[2..].join(" "))) => { eprintln!("não achei esse tema. A lista: lite visual lista"); return glib::ExitCode::FAILURE } _ => {} }
    match c {
        "" | "ajuda" | "--help" | "-h" => { println!("{AJUDA}"); return glib::ExitCode::SUCCESS }
        // no primeiro login: deixa o tema pronto antes das janelas aparecerem
        "tema" => { let v = conf::Visual::le(); v.grava(); tema::aplica(&v); return glib::ExitCode::SUCCESS }
        // usado na montagem: deixa o tema de fábrica pronto pra tela de login e pros efeitos
        "tema-em" => { tema::fabrica(std::path::Path::new(&a.get(2).cloned().unwrap_or_else(|| ".".into()))); return glib::ExitCode::SUCCESS }
        "print" => { let m = match a.get(2).map(String::as_str) { Some("tela") => "-f", Some("janela") => "-w", _ => "-r" }; ui::roda(&format!("xfce4-screenshooter {m}")); return glib::ExitCode::SUCCESS }
        "firewall" => { let o = a.get(2).map_or("", String::as_str); if ["liga", "desliga", "abre", "fecha"].contains(&o) { let ok = std::process::Command::new("pkexec").arg("/usr/lib/litedimension/lite-firewall").args(&a[2..]).status().is_ok_and(|s| s.success()); return if ok { glib::ExitCode::SUCCESS } else { glib::ExitCode::FAILURE } }
            let on = std::process::Command::new("systemctl").args(["-q", "is-active", "lite-firewall.service"]).status().is_ok_and(|s| s.success()); let p = std::fs::read_to_string("/etc/litedimension/portas").unwrap_or_default(); let p = p.split_whitespace().collect::<Vec<_>>().join(", "); println!("Firewall: {}\nPortas que tu abriu: {}\n\nlite firewall liga | desliga\nlite firewall abre 25565    (ou 25565/udp)\nlite firewall fecha 25565", if on { "ligado" } else { "desligado" }, if p.is_empty() { "nenhuma" } else { &p }); return glib::ExitCode::SUCCESS }
        "janela" => { x::da_frente(a.get(2).map_or("", String::as_str)); return glib::ExitCode::SUCCESS }
        "hello" => return hello::roda_app(),
        "loja" => return loja::roda_app(a.get(2).cloned()),
        "atualiza" => return atualiza::roda_app(),
        "joguinhos" => return joguinhos::roda_app(),
        "trava" => { painel::trava(); return glib::ExitCode::SUCCESS }
        _ => {}
    }
    glib::set_prgname(Some("lite")); let app = gtk::Application::new(Some("io.github.litedimension.Mesa"), gio::ApplicationFlags::HANDLES_COMMAND_LINE);
    app.connect_command_line(|app, cl| {
        let a: Vec<String> = cl.arguments().iter().map(|x| x.to_string_lossy().to_string()).collect(); let c = a.get(1).map(String::as_str).unwrap_or(""); let p = a.get(2).cloned().unwrap_or_default();
        let nova = !cl.is_remote(); if nova { if c != "mesa" { eprintln!("a mesa não está ligada (lite mesa)"); return 1 } liga(app); return 0 }
        match c { "menu" => menu::vira(), "painel" => painel::vira(), "wallpapers" => galeria::vira(), "aparencia" => aparencia::abre(&p), "energia" => painel::energia(), "som" => som::pedido(&p), "toca" => som::toca(match p.as_str() { "Next" => "Next", "Previous" => "Previous", "Stop" => "Stop", _ => "PlayPause" }), "brilho" => tela::pedido(&p), "jogo" => casa::poe_jogo(!casa::jogo()), "papel" => if let Some(k) = galeria::acha(&a[2..].join(" ")) { galeria::usa(&k) }, "visual" => { aparencia::tema(&a[2..].join(" ")); } "sai" => app.quit(), _ => { eprintln!("não conheço esse comando"); return 1 } } 0
    });
    app.run()
}
fn liga(app: &gtk::Application) {
    std::mem::forget(app.hold()); casa::comeca(); gtk::Settings::default().inspect(|s| s.set_gtk_enable_animations(casa::v().animacoes));
    mesa::abre(); barra::abre(); avisos::liga(); bandeja::liga(); rede::vigia(); som::le(); for s in [3, 8, 20] { glib::timeout_add_seconds_local_once(s, || if !som::agora().tem { som::le() }); } tela::volta(); discos::vigia(); atualiza::de_vez_em_quando();
    x::vigia(|e| { casa::poe_est(e); barra::janelas(); mesa::olha() }); x::super_sozinho(menu::vira);
}
