//! Leva o visual escolhido pro sistema inteiro: programas GTK, barra de título das janelas, efeitos, cursor e fonte.
use crate::{conf::Visual, cor::{alfa, mix, rgb, Tinta}};
use gtk::cairo::{Context, Format, ImageSurface};
use std::{fs, path::Path, process::Command};

/// CSS das telas da própria Lite Dimension
pub fn css_lite(v: &Visual, composto: bool) -> String {
    let t = v.tinta(); let r = v.raio; let (r2, r3) = (v.raio as f64 * 0.5, v.raio as f64 * 0.87);
    let (card, wcard, winb) = if composto { (alfa(&t.bg, v.tb), alfa(&t.bg, v.tw), alfa(&t.win, v.tj)) } else { (t.bg.clone(), alfa(&t.bg, v.tw), t.win.clone()) };
    let Tinta { bg, ink, acc, acct, dim, line, win, off, .. } = &t; let f = v.tam_fonte; let hora = v.fonte_hora();
    // no estilo pixel os medidores são de quadradinhos; no limpo, uma barra lisa
    let med = if v.estilo == "pixel" { format!("background-image:repeating-linear-gradient(90deg,{acc} 0px,{acc} 6px,transparent 6px,transparent 9px);") } else { format!("background-image:none;background-color:{acc};border-radius:4px;") };
    let trilho = if v.estilo == "pixel" { format!("background-image:repeating-linear-gradient(90deg,{off} 0px,{off} 6px,transparent 6px,transparent 9px);background-color:transparent;") } else { format!("background-image:none;background-color:{off};border-radius:4px;") };
    format!(r#"
.lite, .lite * {{ font-family:"{fonte}"; font-size:{f}pt; color:{ink}; -gtk-icon-shadow:none; text-shadow:none; }}
.lite {{ background-color:{win}; }}
window.nada, .nada {{ background:transparent; }}
.lite button {{ background:none; border:1px solid transparent; box-shadow:none; outline:none; border-radius:{r2}px; padding:0 9px; min-height:34px; min-width:16px; -gtk-outline-radius:{r2}px; transition:background-color .12s; }}
.lite button:hover {{ background-color:{off}; }}
.lite button:active {{ background-color:{line}; }}
.lite button:focus {{ box-shadow:inset 0 0 0 2px {ink}; }}
.lite button:disabled {{ opacity:.4; }}
.lite button.btn {{ border-color:{dim}; padding:0 14px; }}
.lite button.on, .lite button.on:hover {{ background-color:{acc}; color:{acct}; border-color:{acc}; }}
.lite button.on *, .lite button.on:hover * {{ background:none; color:{acct}; }} .lite button.on .dim {{ opacity:.8; }}
.lite .dim {{ color:{dim}; }} .lite .peq {{ font-size:{fp}pt; }} .lite .forte {{ font-weight:600; }} .lite .tit {{ font-size:{ft}pt; font-weight:600; }}
.lite entry {{ background:{bg}; border:1px solid {dim}; border-radius:{r2}px; min-height:40px; padding:0 14px; color:{ink}; caret-color:{acc}; box-shadow:none; }}
.lite entry:focus {{ border-color:{acc}; box-shadow:inset 0 0 0 1px {acc}; }}
.lite entry selection {{ background:{acc}; color:{acct}; }}
.lite list, .lite list row {{ background:none; border:none; }} .lite list row {{ border-radius:{r2}px; padding:0; outline:none; }}
.lite list row:hover, .lite list row:selected {{ background:{off}; }}
.lite scrolledwindow, .lite viewport, .lite stack, .lite flowbox, .lite flowboxchild {{ background:none; border:none; outline:none; }}
.lite flowboxchild {{ padding:0; }}
.lite scrollbar {{ background:none; border:none; }} .lite scrollbar slider {{ background:{line}; border-radius:6px; min-width:6px; min-height:30px; border:3px solid transparent; }}
.lite scale {{ padding:4px 0; min-height:24px; }} .lite scale trough {{ background:{off}; border:none; border-radius:4px; min-height:7px; }} .lite scale highlight {{ background:{acc}; border-radius:4px; border:none; }}
.lite scale slider {{ background:{acc}; border:none; box-shadow:none; border-radius:50%; min-width:17px; min-height:17px; margin:-6px; }}
.lite switch {{ background:{off}; border:1px solid {dim}; border-radius:14px; min-width:42px; min-height:22px; font-size:0; }} .lite switch slider {{ background:{ink}; border:none; border-radius:50%; min-width:18px; min-height:18px; margin:2px; box-shadow:none; }} .lite switch:checked {{ background:{acc}; border-color:{acc}; }} .lite switch:checked slider {{ background:{acct}; }}
.lite switch image {{ color:transparent; -gtk-icon-source:none; }} .lite combobox button {{ border-color:{dim}; }}
.lite separator {{ background:{line}; min-height:1px; min-width:1px; }}
.barra {{ background-color:{card}; border:1px solid {line}; border-radius:{rb}px; padding:0 7px; }}
.barra button {{ min-height:32px; }} .barra button.area {{ min-width:12px; color:{dim}; }} .barra button.area label {{ color:{dim}; }} .barra button.area.aqui {{ border-color:{ink}; }} .barra button.area.aqui label, .barra button.area.tem label {{ color:{ink}; }}
.lite button.app {{ padding:0; border-width:0; }} .lite.barra button.app {{ padding:0 6px; }} .barra button.app.min {{ opacity:.55; }} .barra button.app.foco {{ background-color:{off}; }} .barra .logo {{ padding:0 12px; }} .barra .logo label {{ font-weight:600; }}
.caixa {{ background-color:{winb}; border:1px solid {line}; border-radius:{rj}px; padding:14px; }} .caixa.viva {{ border-color:{acc}; }}
.card {{ background-color:{wcard}; border:1px solid {line}; border-radius:{rc}px; padding:14px 18px 16px; }} .card.limpa {{ background:none; border-color:transparent; }} .card.arrasta {{ border:2px dashed {acc}; }}
.hora, .hora * {{ font-family:"{hora}"; font-weight:900; font-size:{fh}pt; color:{acc}; }}
.med trough, .med block {{ min-height:9px; border:none; border-radius:0; }} .med trough {{ background-color:transparent; box-shadow:none; {trilho} padding:0; }} .med progress {{ background-color:transparent; box-shadow:none; {med} border:none; min-height:9px; border-radius:0; }} .med {{ padding:0; min-height:9px; }}
.dia {{ min-width:26px; min-height:24px; padding:0; }} .dia.hoje {{ background:{acc}; border-radius:6px; color:{acct}; }} 
.lite button.tile {{ background-color:{off}; min-height:54px; padding:0 13px; border-radius:{r2}px; }} .lite button.tile:hover {{ background-color:{line}; }} .lite button.tile.on, .lite button.tile.on:hover {{ background-color:{acc}; }} .lite button.tile.on label {{ color:{acct}; }}
.aviso {{ background-color:{winb}; border:1px solid {acc}; border-radius:{rj}px; padding:12px; }} .aviso.lista {{ background-color:{bg}; border-color:{line}; border-radius:{r2}px; }}
.lite button.fechar {{ min-height:26px; min-width:12px; padding:0 7px; }}
.lite button.papel {{ padding:4px; border:2px solid transparent; min-height:0; }} .lite button.papel.on, .lite button.papel.on:hover {{ background:none; border-color:{acc}; }} .lite button.papel.on *, .lite button.papel.on:hover * {{ color:{ink}; }}
.lite button.cor {{ min-width:32px; min-height:32px; padding:0; border:1px solid {line}; border-radius:8px; }} .lite button.cor.on {{ box-shadow:0 0 0 2px {win},0 0 0 4px {ink}; }}
.letra {{ background:{ink}; color:{bg}; border-radius:{r2}px; font-weight:600; font-size:{ft}pt; }} .lite .letra {{ color:{bg}; }}
.azul {{ background-color:{bg}; border:1px solid {line}; border-radius:{r2}px; padding:8px 10px; }} .lite checkbutton {{ padding:2px; }} .lite check {{ min-width:18px; min-height:18px; border:1px solid {dim}; background:{bg}; color:{acct}; margin-right:8px; border-radius:4px; box-shadow:none; }} .lite check:checked {{ background:{acc}; border-color:{acc}; color:{acct}; }}
.lite textview, .lite textview text {{ background:{bg}; color:{ink}; }} .lite textview {{ padding:8px; border-radius:{r2}px; }} .lite progressbar:not(.med) trough {{ min-height:4px; background:{off}; border:none; border-radius:2px; }} .lite progressbar:not(.med) progress {{ min-height:4px; background:{acc}; border:none; border-radius:2px; }} .lite spinner {{ color:{ink}; }}
.abas {{ border-bottom:1px solid {line}; padding:8px 12px; }} .abas button label {{ color:{dim}; }} .abas button.on label {{ color:{acct}; }}
.lite menu, .lite.menu {{ background:{win}; border:1px solid {dim}; border-radius:0; padding:6px; }} .lite menuitem {{ min-height:34px; padding:0 13px; border-radius:{r2}px; }} .lite menuitem:hover {{ background:{off}; }}
"#, fonte = v.fonte, fp = f - 2, ft = f + 3, fh = 58, rb = if composto { r3 } else { 0.0 }, rj = if composto { r3 } else { 0.0 }, rc = r)
}

/// tema dos programas GTK 3: parte do Adwaita, que já cobre tudo, e troca cor, canto e borda
fn css_gtk(v: &Visual) -> String {
    let t = v.tinta(); let Tinta { bg, ink, acc, acct, dim, line, win, off, claro } = &t; let r = v.raio as f64 * 0.5; let base = if *claro { "gtk-contained.css" } else { "gtk-contained-dark.css" }; let hov = mix(win, ink, 0.1);
    format!(r#"@import url("resource:///org/gtk/libgtk/theme/Adwaita/{base}");
@define-color theme_bg_color {win}; @define-color theme_fg_color {ink}; @define-color theme_base_color {bg}; @define-color theme_text_color {ink}; @define-color theme_selected_bg_color {acc}; @define-color theme_selected_fg_color {acct}; @define-color insensitive_fg_color {dim}; @define-color borders {line}; @define-color accent_color {acc}; @define-color accent_bg_color {acc}; @define-color accent_fg_color {acct};
* {{ outline-color:{acc}; -gtk-icon-shadow:none; text-shadow:none; }}
window, .background, dialog, messagedialog, .dialog-vbox, notebook > stack:not(:only-child), assistant {{ background-color:{win}; color:{ink}; }}
.view, iconview, textview text, treeview.view, list, placessidebar, .sidebar, .sidebar list, stacksidebar, columnview, notebook > stack {{ background-color:{win}; color:{ink}; }}
entry, spinbutton, textview, textview text, textview.view text, .view:not(.sidebar) {{ background-color:{bg}; color:{ink}; caret-color:{acc}; }}
entry, spinbutton:not(.vertical) {{ border:1px solid {dim}; border-radius:{r}px; box-shadow:none; min-height:32px; }} entry:focus, spinbutton:focus {{ border-color:{acc}; box-shadow:inset 0 0 0 1px {acc}; }}
spinbutton button, entry button {{ border:none; background:none; box-shadow:none; }}
label, .dim-label {{ color:inherit; }} .dim-label {{ color:{dim}; opacity:1; }}
button, combobox button.combo, .linked > button {{ background:{win}; color:{ink}; border:1px solid {dim}; border-radius:{r}px; box-shadow:none; min-height:26px; transition:background-color .12s; }}
button:hover {{ background:{off}; }} button:active, button:checked {{ background:{acc}; color:{acct}; border-color:{acc}; }} button:checked label, button:checked image, button:active label {{ color:{acct}; }} button:disabled {{ color:{dim}; border-color:{line}; background:none; opacity:.6; }}
button.flat, toolbar button, headerbar button.titlebutton, notebook > header button, placessidebar button, .sidebar button, pathbar button:not(.image-button), menubar button, infobar button.close {{ border-color:transparent; background:none; }} button.flat:hover, toolbar button:hover {{ background:{off}; }} pathbar button:checked {{ background:{off}; color:{ink}; }} pathbar button:checked label {{ color:{ink}; }}
button.suggested-action, button.default {{ background:{acc}; color:{acct}; border-color:{acc}; }} button.suggested-action label, button.default label {{ color:{acct}; }} button.destructive-action {{ background:#d6336c; color:#fff; border-color:#d6336c; }}
headerbar, .titlebar {{ background:{win}; color:{ink}; border-bottom:1px solid {line}; box-shadow:none; min-height:42px; border-radius:0; }}
toolbar, .toolbar, .primary-toolbar toolbar, menubar, statusbar, actionbar > revealer > box, searchbar > revealer > box {{ background:{win}; color:{ink}; border-color:{line}; box-shadow:none; }}
menu, .menu, .context-menu, popover, popover.background {{ background:{win}; color:{ink}; border:1px solid {dim}; border-radius:0; box-shadow:none; padding:4px; }} popover {{ border-radius:{r}px; }}
menuitem, modelbutton {{ min-height:24px; padding:4px 8px; border-radius:{r}px; color:{ink}; }} menuitem:hover, modelbutton:hover, menubar > menuitem:hover {{ background:{off}; color:{ink}; box-shadow:none; }} menuitem:hover label {{ color:{ink}; }} menuitem accelerator {{ color:{dim}; }}
*:selected, *:selected:focus, .view:selected, iconview:selected, row:selected, treeview.view:selected, textview text selection, textview.view text selection, entry selection, label selection, calendar:selected, flowboxchild:selected {{ background-color:{acc}; color:{acct}; }} row:selected label, row:selected image {{ color:{acct}; }}
row:hover, treeview.view:hover {{ background-color:{hov}; }} row:selected:hover {{ background-color:{acc}; }}
treeview.view header button {{ background:{win}; border:none; border-bottom:1px solid {line}; border-radius:0; color:{dim}; }} treeview.view.trough {{ background:{off}; }} treeview.view.progressbar {{ background:{acc}; color:{acct}; }}
notebook > header {{ background:{win}; border-color:{line}; box-shadow:none; }} notebook > header tab {{ background:none; border:none; box-shadow:none; color:{dim}; min-height:26px; border-radius:{r}px; margin:4px 2px; }} notebook > header tab:checked, notebook > header tab:checked label {{ background:{acc}; color:{acct}; }} notebook, notebook > stack {{ border-color:{line}; }}
check, radio {{ background:{bg}; border:1px solid {dim}; box-shadow:none; color:{ink}; min-width:16px; min-height:16px; }} check:checked, radio:checked, check:indeterminate {{ background:{acc}; border-color:{acc}; color:{acct}; }}
switch {{ background:{off}; border:1px solid {dim}; border-radius:14px; box-shadow:none; }} switch:checked {{ background:{acc}; border-color:{acc}; }} switch slider {{ background:{ink}; border:none; box-shadow:none; border-radius:50%; min-width:20px; min-height:20px; }} switch:checked slider {{ background:{acct}; }}
scale trough, progressbar trough, levelbar trough {{ background:{off}; border:none; box-shadow:none; border-radius:4px; }} scale highlight, progressbar progress, levelbar block.filled {{ background:{acc}; border:none; box-shadow:none; border-radius:4px; }} scale slider {{ background:{acc}; border:none; box-shadow:none; }}
scrollbar {{ background:{win}; border:none; }} scrollbar slider {{ background:{line}; border-radius:8px; border:3px solid transparent; min-width:7px; min-height:7px; }} scrollbar slider:hover {{ background:{dim}; }}
separator, paned > separator {{ background:{line}; }} frame > border, .frame {{ border-color:{line}; box-shadow:none; }} scrolledwindow.frame, scrolledwindow frame {{ border-color:{line}; }}
tooltip, tooltip.background {{ background:{ink}; color:{bg}; border:none; border-radius:{r}px; box-shadow:none; }} tooltip * {{ color:{bg}; background:none; }}
infobar > revealer > box, infobar.info > revealer > box, infobar.warning > revealer > box, infobar.error > revealer > box, infobar.question > revealer > box {{ background:{off}; background-image:none; color:{ink}; border:none; }} *:link, link, button:link {{ color:{acc}; }}
decoration {{ box-shadow:none; border-radius:0; border:1px solid {line}; margin:0; }}
.thunar .standard-view .view, .thunar .sidebar, .thunar .sidebar .view {{ background-color:{win}; }} .thunar .sidebar .view:selected, .thunar .standard-view .view:selected {{ background-color:{acc}; color:{acct}; }} .thunar toolbar {{ padding:4px; }} .xfce4-panel.background {{ background:{win}; color:{ink}; }}
"#)
}

/// barra de título: 40 px, borda fina, e os três botões
fn janela(p: &Path, v: &Visual) -> std::io::Result<()> {
    fs::create_dir_all(p)?; let t = v.tinta(); let (alt, larg, raio) = (38, 40, (v.raio as f64 * 0.87).min(20.0)); let b = 3;
    let cor = |c: &Context, h: &str| { let x = rgb(h); c.set_source_rgb(x[0] / 255.0, x[1] / 255.0, x[2] / 255.0) };
    let faz = |nome: String, w: i32, h: i32, f: &dyn Fn(&Context)| { if let Ok(s) = ImageSurface::create(Format::ARgb32, w.max(1), h.max(1)) { if let Ok(c) = Context::new(&s) { f(&c) } if let Ok(mut a) = fs::File::create(p.join(nome + ".png")) { let _ = s.write_to_png(&mut a); } } };
    for (est, linha) in [("active", &t.acc), ("inactive", &t.line)] {
        let cx = (raio.ceil() as i32).max(b + 1);
        for i in 1..=5 { faz(format!("title-{i}-{est}"), 8, alt, &|c| { cor(c, &t.win); let _ = c.paint(); cor(c, linha); c.rectangle(0.0, 0.0, 8.0, 1.0); let _ = c.fill(); cor(c, &t.line); c.rectangle(0.0, alt as f64 - 1.0, 8.0, 1.0); let _ = c.fill(); }) }
        for (lado, dir) in [("left", false), ("right", true)] {
            faz(format!("top-{lado}-{est}"), cx, alt, &|c| { if dir { c.translate(cx as f64, 0.0); c.scale(-1.0, 1.0) } cor(c, &t.win); let _ = c.paint(); cor(c, &t.line); c.rectangle(0.0, alt as f64 - 1.0, cx as f64, 1.0); let _ = c.fill(); cor(c, linha); c.set_line_width(1.0);
                if raio >= 1.0 { c.move_to(0.5, alt as f64); c.line_to(0.5, raio); c.arc(raio, raio, raio - 0.5, std::f64::consts::PI, 1.5 * std::f64::consts::PI); c.line_to(cx as f64, 0.5) } else { c.move_to(0.5, alt as f64); c.line_to(0.5, 0.5); c.line_to(cx as f64, 0.5) } let _ = c.stroke(); });
            faz(format!("{lado}-{est}"), b, 8, &|c| { cor(c, &t.win); let _ = c.paint(); cor(c, linha); c.rectangle(if dir { b as f64 - 1.0 } else { 0.0 }, 0.0, 1.0, 8.0); let _ = c.fill(); });
            faz(format!("bottom-{lado}-{est}"), b.max(16), b, &|c| { let w = b.max(16) as f64; cor(c, &t.win); let _ = c.paint(); cor(c, linha); c.rectangle(0.0, b as f64 - 1.0, w, 1.0); c.rectangle(if dir { w - 1.0 } else { 0.0 }, 0.0, 1.0, b as f64); let _ = c.fill(); });
        }
        faz(format!("bottom-{est}"), 8, b, &|c| { cor(c, &t.win); let _ = c.paint(); cor(c, linha); c.rectangle(0.0, b as f64 - 1.0, 8.0, 1.0); let _ = c.fill(); });
    }
    for (nome, des) in [("hide", 0), ("maximize", 1), ("maximize-toggled", 2), ("close", 3)] {
        for est in ["active", "inactive", "prelight", "pressed"] {
            faz(format!("{nome}-{est}"), larg, alt, &|c| {
                cor(c, &t.win); let _ = c.paint(); cor(c, &t.acc); c.rectangle(0.0, 0.0, larg as f64, 1.0); if est == "inactive" { cor(c, &t.line) } let _ = c.fill(); cor(c, &t.line); c.rectangle(0.0, alt as f64 - 1.0, larg as f64, 1.0); let _ = c.fill();
                let quente = est == "prelight" || est == "pressed"; let (x, y, w, h, q) = (3.0, 5.0, larg as f64 - 6.0, alt as f64 - 11.0, (v.raio as f64 * 0.4).min(10.0));
                if quente { cor(c, if des == 3 { &t.acc } else { &t.off }); c.new_path(); use std::f64::consts::PI; c.arc(x + w - q, y + q, q, -PI / 2.0, 0.0); c.arc(x + w - q, y + h - q, q, 0.0, PI / 2.0); c.arc(x + q, y + h - q, q, PI / 2.0, PI); c.arc(x + q, y + q, q, PI, 1.5 * PI); let _ = c.fill(); }
                cor(c, if quente && des == 3 { &t.acct } else if est == "inactive" { &t.dim } else { &t.ink }); c.set_line_width(1.6); let (mx, my) = (larg as f64 / 2.0, alt as f64 / 2.0 - 0.5);
                match des { 0 => { c.move_to(mx - 5.0, my); c.line_to(mx + 5.0, my) } 1 => c.rectangle(mx - 4.5, my - 4.5, 9.0, 9.0), 2 => { c.rectangle(mx - 5.0, my - 2.0, 7.0, 7.0); c.move_to(mx - 2.0, my - 2.0); c.line_to(mx - 2.0, my - 5.0); c.line_to(mx + 5.0, my - 5.0); c.line_to(mx + 5.0, my + 2.0); c.line_to(mx + 2.0, my + 2.0) } _ => { c.move_to(mx - 4.5, my - 4.5); c.line_to(mx + 4.5, my + 4.5); c.move_to(mx + 4.5, my - 4.5); c.line_to(mx - 4.5, my + 4.5) } } let _ = c.stroke();
            })
        }
    }
    fs::write(p.join("themerc"), format!("active_text_color={}\ninactive_text_color={}\nbutton_offset=3\nbutton_spacing=0\nfull_width_title=true\nshow_app_icon=false\ntitle_shadow_active=false\ntitle_shadow_inactive=false\ntitle_horizontal_offset=14\ntitle_vertical_offset_active=1\ntitle_vertical_offset_inactive=1\nmaximized_offset=0\nshadow_delta_height=0\nshadow_delta_width=0\nshadow_delta_x=0\nshadow_delta_y=0\nshadow_opacity=0\n", t.ink, t.dim))
}

/// efeitos: sombra, canto redondo, desfoque e animação
fn picom(v: &Visual, leve: bool) -> String {
    let r = (v.raio as f64 * 0.87).round() as i32; let anim = v.animacoes && !leve;
    let blur = if v.blur && !leve { "blur: { method = \"dual_kawase\"; strength = 4; };\n" } else { "" };
    let an = if anim { "animations = (\n  { triggers = [\"open\", \"show\"]; preset = \"appear\"; scale = 0.9; duration = 0.18; },\n  { triggers = [\"close\", \"hide\"]; preset = \"disappear\"; scale = 0.92; duration = 0.14; },\n  { triggers = [\"geometry\"]; preset = \"geometry-change\"; duration = 0.16; }\n);\n" } else { "" };
    format!("# Escrito pela Aparência da Lite Dimension: o que for mudado aqui é trocado na próxima vez que o visual mudar\ncorner-radius = {r};\nshadow = {};\nshadow-radius = 20;\nshadow-opacity = 0.5;\nshadow-offset-x = -20;\nshadow-offset-y = -12;\nfading = false;\nuse-damage = true;\ndetect-transient = true;\nunredir-if-possible = true;\n{blur}{an}rules = (\n  {{ match = \"window_type = 'desktop'\"; corner-radius = 0; shadow = false; blur-background = false; animations = (); }},\n  {{ match = \"window_type = 'dock'\"; shadow = false; animations = (); }},\n  {{ match = \"window_type = 'tooltip'\"; shadow = false; corner-radius = {}; blur-background = false; }},\n  {{ match = \"window_type = 'popup_menu' || window_type = 'dropdown_menu' || window_type = 'menu'\"; corner-radius = {}; }},\n  {{ match = \"class_i = 'lite' && fullscreen\"; blur-background = false; animations = ({{ triggers = [\"open\", \"show\"]; preset = \"appear\"; scale = 1.0; duration = 0.12; }}, {{ triggers = [\"close\", \"hide\"]; preset = \"disappear\"; scale = 1.0; duration = 0.1; }}); }},\n  {{ match = \"fullscreen || _NET_WM_STATE@[*] = '_NET_WM_STATE_MAXIMIZED_VERT'\"; corner-radius = 0; shadow = false; }}\n);\n", !leve, (r / 2).min(8), (r / 2).max(0))
}

fn xf(canal: &str, chave: &str, tipo: &str, val: &str) { let _ = Command::new("xfconf-query").args(["-c", canal, "-p", chave, "-n", "-t", tipo, "-s", val]).status(); }

fn escreve(p: &Path, nome: &str, v: &Visual, mais: &str) { let _ = fs::create_dir_all(p.join("gtk-3.0")); let _ = fs::write(p.join("gtk-3.0/gtk.css"), css_gtk(v) + mais); let _ = janela(&p.join("xfwm4"), v); let _ = fs::write(p.join("index.theme"), format!("[Desktop Entry]\nType=X-GNOME-Metatheme\nName={nome}\nComment=Feito pela Aparência da Lite Dimension\n")); }
/// o tema de fábrica num lugar do sistema: a tela de login e quem nunca abriu a Aparência usam este
pub fn fabrica(raiz: &Path) {
    let v = Visual::default(); let t = v.tinta(); let r = v.raio;
    let login = format!("#panel_window {{ background:transparent; color:{ink}; font-weight:600; }} #panel_window menubar, #panel_window menubar > menuitem {{ background:transparent; color:{ink}; }} #panel_window menubar > menuitem:hover {{ background:{off}; }}\n#login_window, #shutdown_dialog, #restart_dialog {{ background:{win}; border:1px solid {line}; border-radius:{r}px; }} #login_window #content_frame, #login_window #buttonbox_frame {{ background:transparent; border:none; }} #login_window button {{ min-height:34px; padding:0 16px; }} #login_window entry {{ min-height:38px; }} #user_image {{ border-radius:{r}px; border:1px solid {line}; }}\n", ink = t.ink, off = t.off, win = t.win, line = t.line);
    escreve(&raiz.join("themes/Lite"), "Lite", &v, &login); let p = raiz.join("litedimension/picom"); let _ = fs::create_dir_all(&p); let _ = fs::write(p.join("hypr.conf"), picom(&v, false)); let _ = fs::write(p.join("hypr-leve.conf"), picom(&v, true));
}

/// escreve o tema e avisa o sistema. Alterna entre dois nomes, porque os programas só relêem quando o nome muda
pub fn aplica(v: &Visual) {
    let base = gtk::glib::user_data_dir().join("themes"); let agora = Command::new("xfconf-query").args(["-c", "xsettings", "-p", "/Net/ThemeName"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let nome = if agora == "Lite-A" { "Lite-B" } else { "Lite-A" }; let p = base.join(nome); let _ = fs::remove_dir_all(&p); escreve(&p, nome, v, "");
    // programas novos (GTK 4) leem as cores daqui
    let t = v.tinta(); let g4 = gtk::glib::user_config_dir().join("gtk-4.0"); let f4 = g4.join("gtk.css"); let marca = "/* Lite Dimension */"; if fs::read_to_string(&f4).map_or(true, |s| s.starts_with(marca)) { let _ = fs::create_dir_all(&g4);
        let _ = fs::write(&f4, format!("{marca}\n:root {{ --accent-bg-color:{0}; --accent-fg-color:{1}; --accent-color:{0}; --window-bg-color:{2}; --window-fg-color:{3}; --view-bg-color:{4}; --view-fg-color:{3}; --headerbar-bg-color:{2}; --headerbar-fg-color:{3}; --sidebar-bg-color:{2}; --card-bg-color:{5}; --popover-bg-color:{2}; --dialog-bg-color:{2}; }}\n@define-color accent_bg_color {0};\n@define-color accent_fg_color {1};\n@define-color window_bg_color {2};\n@define-color window_fg_color {3};\n@define-color view_bg_color {4};\n", t.acc, t.acct, t.win, t.ink, t.bg, mix(&t.win, &t.ink, 0.06))); }
    let pc = crate::conf::pasta(); let mut mudou = false; for (n, l) in [("picom-hypr.conf", false), ("picom-hypr-leve.conf", true)] { let (f, t) = (pc.join(n), picom(v, l)); if fs::read_to_string(&f).map_or(true, |a| a != t) { mudou = true; let _ = fs::write(f, t); } }
    xf("xsettings", "/Net/ThemeName", "string", nome); xf("xfwm4", "/general/theme", "string", nome);
    let ic = match (v.icones.as_str(), t.claro) { ("traco", _) => "Adwaita", _ => "Lite" }; xf("xsettings", "/Net/IconThemeName", "string", ic);
    let ft = format!("{} {}", v.fonte, v.tam_fonte - 1); xf("xsettings", "/Gtk/FontName", "string", &ft); xf("xfwm4", "/general/title_alignment", "string", "left"); xf("xfwm4", "/general/title_font", "string", &format!("{} Semi-Bold {}", v.fonte, v.tam_fonte - 1)); xf("xsettings", "/Gtk/CursorThemeSize", "int", &v.cursor.to_string());
    let _ = Command::new("gsettings").args(["set", "org.gnome.desktop.interface", "color-scheme", if t.claro { "prefer-light" } else { "prefer-dark" }]).status();
    // terminal
    xf("xfce4-terminal", "/color-background", "string", &t.bg); xf("xfce4-terminal", "/color-foreground", "string", &t.ink); xf("xfce4-terminal", "/color-cursor", "string", &t.acc); xf("xfce4-terminal", "/color-cursor-use-default", "bool", "false");
    // (o picom percebe sozinho que o arquivo mudou). Ele pode perder um desenho enquanto recarrega: pede tudo de novo depois
    if mudou { std::thread::sleep(std::time::Duration::from_millis(1200)); gtk::glib::MainContext::default().invoke(crate::mesa::redesenha) }
}
