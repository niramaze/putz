// Putz – Frühjahrsputz für Windows.
// Eine .exe, zwei Ansichten:
// - Aus dem Downloads-Ordner gestartet: Installer mit einem Knopf „Installieren“.
// - Aus dem Installationsordner (Startmenü): Putz-Fenster mit Auswahl und Protokoll.
// Die .exe fordert beim Start einmal Administratorrechte an (Manifest), danach kommt keine
// weitere Sicherheitsabfrage.
//
// Copyright © 2026 niramaze · Lizenz CC BY 4.0 · https://github.com/niramaze · https://niramaze.ch
// Verwendete Bausteine: Rust (MIT/Apache-2.0), egui/eframe (MIT/Apache-2.0),
// winget (Microsoft), DISM (Microsoft), Windows PowerShell (Microsoft).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

mod updater;

const APP: &str = "Putz";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const COPYRIGHT: &str = "© 2026 niramaze · CC BY 4.0 · github.com/niramaze · niramaze.ch";
const CREDITS: &str = "Bausteine: Rust, egui/eframe, ureq, serde, serde_json, sha2, winresource (MIT/Apache-2.0); winget, DISM, PowerShell (Microsoft). Details: NOTICE.txt.";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---------- Pfade & Installation ----------

fn install_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("Programs").join(APP)
}

fn installed_exe() -> PathBuf {
    install_dir().join("putz.exe")
}

fn start_menu_link() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base)
        .join(r"Microsoft\Windows\Start Menu\Programs")
        .join(format!("{APP}.lnk"))
}

// Escaping für einfache Anführungszeichen in PowerShell (z. B. Benutzernamen mit ')
fn ps_quote(s: &str) -> String {
    s.replace('\'', "''")
}

fn is_installed_copy() -> bool {
    match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_lowercase() == installed_exe().to_string_lossy().to_lowercase(),
        Err(_) => false,
    }
}

fn install() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = install_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Ordner anlegen: {e}"))?;
    let target = installed_exe();
    if exe.to_string_lossy().to_lowercase() != target.to_string_lossy().to_lowercase() {
        std::fs::copy(&exe, &target).map_err(|e| format!("Programm kopieren: {e}"))?;
    }
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';\
         $s.WorkingDirectory='{}';\
         $s.Description='Putz – Frühjahrsputz für Windows';\
         $s.Save();\
         $lnk='{}'; $b=[IO.File]::ReadAllBytes($lnk); $b[0x15] = $b[0x15] -bor 0x20; [IO.File]::WriteAllBytes($lnk,$b)",
        ps_quote(&start_menu_link().display().to_string()),
        ps_quote(&target.display().to_string()),
        ps_quote(&dir.display().to_string()),
        ps_quote(&start_menu_link().display().to_string())
    );
    let ok = hidden("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return Err("Startmenü-Eintrag konnte nicht erstellt werden.".into());
    }
    Ok(format!(
        "Installiert in:\n{}\n\nStartmenü: „{APP}“. Beim Start fragt Windows einmal nach Administratorrechten.",
        dir.display()
    ))
}

// ---------- Aufgaben ----------

#[derive(Clone)]
struct Options {
    update: bool,
    close_apps: bool,
    downloads: bool,
    temp: bool,
    recycle: bool,
    storage_sense: bool,
    dism: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            update: true,
            close_apps: false,
            downloads: true,
            temp: true,
            recycle: false,
            storage_sense: true,
            dism: true,
        }
    }
}

enum Msg {
    Line(String),
    Done { reboot_needed: bool },
    Manifest(Result<updater::Manifest, String>),
    Beenden,
}

fn hidden(program: &str) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

fn send_lines(tx: &Sender<Msg>, text: &str) {
    for line in text.lines() {
        if !line.trim().is_empty() {
            let _ = tx.send(Msg::Line(line.trim_end().to_string()));
        }
    }
}

fn run_cmd(tx: &Sender<Msg>, program: &str, args: &[&str]) {
    match hidden(program).args(args).output() {
        Ok(o) => {
            send_lines(tx, &String::from_utf8_lossy(&o.stdout));
            send_lines(tx, &String::from_utf8_lossy(&o.stderr));
            if !o.status.success() {
                let _ = tx.send(Msg::Line(format!("{program} beendet mit Code {:?}", o.status.code())));
            }
        }
        Err(e) => {
            let _ = tx.send(Msg::Line(format!("{program} nicht gefunden: {e}")));
        }
    }
}

fn run_ps(tx: &Sender<Msg>, script: &str) -> String {
    match hidden("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output()
    {
        Ok(o) => {
            let out = String::from_utf8_lossy(&o.stdout).to_string();
            send_lines(tx, &out);
            send_lines(tx, &String::from_utf8_lossy(&o.stderr));
            out
        }
        Err(e) => {
            let _ = tx.send(Msg::Line(format!("PowerShell nicht startbar: {e}")));
            String::new()
        }
    }
}

fn run_tasks(opts: Options, tx: Sender<Msg>) {
    if opts.update {
        let _ = tx.send(Msg::Line("== Programme aktualisieren (winget) ==".into()));
        let common = [
            "upgrade", "--all", "--silent", "--accept-package-agreements",
            "--accept-source-agreements", "--disable-interactivity",
        ];
        run_cmd(&tx, "winget", &common);
        run_cmd(&tx, "winget", &[&common[..], &["--source", "msstore"][..]].concat());
    }

    if opts.close_apps {
        let _ = tx.send(Msg::Line("== Offene Programme schliessen ==".into()));
        run_ps(&tx, r#"
            $keep = 'explorer','powershell','pwsh','WindowsTerminal','cmd','conhost','Claude',
                    'ShellExperienceHost','StartMenuExperienceHost','SearchHost','sihost',
                    'ctfmon','TextInputHost','SystemSettings','ApplicationFrameHost','putz';
            Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $keep -notcontains $_.ProcessName } |
                ForEach-Object { if ($_.CloseMainWindow()) { 'geschlossen: ' + $_.ProcessName } };
            Start-Sleep -Seconds 5;
            $offen = Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $keep -notcontains $_.ProcessName } |
                Select-Object -ExpandProperty ProcessName -Unique;
            if ($offen) { 'Noch offen (evtl. ungespeichert): ' + ($offen -join ', ') } else { 'Alle Programme geschlossen.' }
        "#);
    }

    if opts.downloads {
        let _ = tx.send(Msg::Line("== Downloads älter als 3 Monate in den Papierkorb ==".into()));
        run_ps(&tx, r#"
            Add-Type -AssemblyName Microsoft.VisualBasic
            $cut = (Get-Date).AddMonths(-3)
            $n = 0
            Get-ChildItem (Join-Path $env:USERPROFILE 'Downloads') -File -Recurse -Attributes '!ReparsePoint' -ErrorAction SilentlyContinue |
                Where-Object { $_.LastWriteTime -lt $cut -and -not ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) } | ForEach-Object {
                    try { [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($_.FullName, 'OnlyErrorDialogs', 'SendToRecycleBin'); $n++ }
                    catch { 'Übersprungen: ' + $_.Name }
                }
            "$n alte Download-Datei(en) in den Papierkorb verschoben."
        "#);
    }

    if opts.temp {
        let _ = tx.send(Msg::Line("== Temp-Ordner säubern ==".into()));
        run_ps(&tx, r#"
            $fail = 0
            Get-ChildItem $env:TEMP -Force -ErrorAction SilentlyContinue | ForEach-Object {
                try { Remove-Item $_.FullName -Recurse -Force -ErrorAction Stop } catch { $fail++ }
            }
            "Temp-Ordner durchsucht. Nicht löschbar (gerade in Benutzung): $fail Eintrag/Einträge."
        "#);
    }

    if opts.recycle {
        let _ = tx.send(Msg::Line("== Papierkorb leeren (endgültig) ==".into()));
        run_ps(&tx, "Clear-RecycleBin -Force -ErrorAction SilentlyContinue; 'Papierkorb geleert.'");
    }

    if opts.storage_sense {
        let _ = tx.send(Msg::Line("== Speicheroptimierung einschalten ==".into()));
        run_ps(&tx, r#"
            $sp = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy'
            if (-not (Test-Path $sp)) { New-Item -Path $sp -Force | Out-Null }
            Set-ItemProperty -Path $sp -Name '01' -Value 1 -Type DWord
            'Speicheroptimierung ist eingeschaltet.'
        "#);
    }

    if opts.dism {
        let _ = tx.send(Msg::Line("== Windows-Komponenten bereinigen (DISM, dauert einige Minuten) ==".into()));
        run_cmd(&tx, "Dism.exe", &["/online", "/Cleanup-Image", "/StartComponentCleanup"]);
    }

    let pending = run_ps(&tx, r#"
        $p = (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or
             (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired')
        if ($p) { 'NEUSTART_NOETIG' }
    "#)
    .contains("NEUSTART_NOETIG");

    let _ = tx.send(Msg::Line("== Fertig ==".into()));
    let _ = tx.send(Msg::Done { reboot_needed: pending });
}

// ---------- Fenster ----------

enum Mode {
    Installer,
    Putz,
}

struct PutzApp {
    mode: Mode,
    status: String,
    installed: bool,
    opts: Options,
    running: bool,
    log: Vec<String>,
    rx: Option<Receiver<Msg>>,
    reboot_needed: bool,
    manifest: Option<updater::Manifest>,
    auswahl: usize,
    update_status: String,
    schliessen: bool,
}

impl PutzApp {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            status: "Bereit.".into(),
            installed: false,
            opts: Options::default(),
            running: false,
            log: Vec::new(),
            rx: None,
            reboot_needed: false,
            manifest: None,
            auswahl: 0,
            update_status: String::new(),
            schliessen: false,
        }
    }

    fn start(&mut self) {
        let (tx, rx) = channel();
        let opts = self.opts.clone();
        self.log.clear();
        self.reboot_needed = false;
        self.running = true;
        self.rx = Some(rx);
        thread::spawn(move || run_tasks(opts, tx));
    }

    fn drain(&mut self) {
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    Msg::Line(l) => self.log.push(l),
                    Msg::Done { reboot_needed } => {
                        self.running = false;
                        self.reboot_needed = reboot_needed;
                    }
                    Msg::Manifest(Ok(m)) => {
                        self.update_status = if updater::ist_neuer(&m.neueste, VERSION) {
                            format!("Update verfügbar: {}", m.neueste)
                        } else {
                            "Du hast die neueste Version.".to_string()
                        };
                        self.auswahl = m
                            .versionen
                            .iter()
                            .position(|r| r.version == m.neueste)
                            .unwrap_or(0);
                        self.manifest = Some(m);
                    }
                    Msg::Manifest(Err(e)) => self.update_status = e,
                    Msg::Beenden => self.schliessen = true,
                }
            }
        }
    }

    fn suche_updates(&mut self) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.update_status = "Suche nach Updates …".into();
        thread::spawn(move || {
            let _ = tx.send(Msg::Manifest(updater::lade_manifest()));
        });
    }

    fn installiere(&mut self, rel: updater::Release) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.running = true;
        self.log.clear();
        self.log.push(format!("== Version {} installieren ==", rel.version));
        thread::spawn(move || {
            let ergebnis = updater::lade_verifiziert(&rel)
                .and_then(|neu| updater::ersetze_und_starte(&neu, &installed_exe()));
            match ergebnis {
                Ok(()) => {
                    let _ = tx.send(Msg::Beenden);
                }
                Err(e) => {
                    let _ = tx.send(Msg::Line(format!("Fehler: {e}")));
                    let _ = tx.send(Msg::Done { reboot_needed: false });
                }
            }
        });
    }

    fn update_ui(&mut self, ui: &mut egui::Ui) {
        ui.group(|ui| {
            ui.label(format!("Installierte Version: {VERSION}"));
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.running, egui::Button::new("Nach Updates suchen"))
                    .clicked()
                {
                    self.suche_updates();
                }
                ui.label(&self.update_status);
            });
            if let Some(m) = self.manifest.clone() {
                ui.horizontal(|ui| {
                    ui.label("Version wählen:");
                    let aktuell = m
                        .versionen
                        .get(self.auswahl)
                        .map(|r| r.version.clone())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("version")
                        .selected_text(aktuell)
                        .show_ui(ui, |ui| {
                            for (i, r) in m.versionen.iter().enumerate() {
                                let text = format!("{} ({})", r.version, r.datum);
                                ui.selectable_value(&mut self.auswahl, i, text);
                            }
                        });
                });
                if let Some(rel) = m.versionen.get(self.auswahl).cloned() {
                    ui.small(&rel.notizen);
                    let ist_aktuell = rel.version == VERSION;
                    let text = if ist_aktuell {
                        "Diese Version ist schon installiert".to_string()
                    } else {
                        format!("Version {} installieren (auch ältere möglich)", rel.version)
                    };
                    if ui
                        .add_enabled(!self.running && !ist_aktuell, egui::Button::new(text))
                        .clicked()
                    {
                        self.installiere(rel);
                    }
                }
            }
        });
        ui.add_space(6.0);
    }

    fn footer(ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.separator();
        ui.small(COPYRIGHT);
        ui.small(CREDITS);
        ui.small(format!("Version {VERSION}"));
    }

    fn installer_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading(format!("{APP} installieren"));
        ui.add_space(6.0);
        ui.label(
            "Installiert Putz in deinen Benutzerordner und legt einen Eintrag im Startmenü an. \
             Beim Start fragt Windows einmal nach Administratorrechten – das ist alles.",
        );
        ui.add_space(12.0);
        ui.label(&self.status);
        ui.add_space(12.0);
        if self.installed {
            ui.horizontal(|ui| {
                if ui.button("Jetzt starten").clicked() {
                    let _ = Command::new(installed_exe()).spawn();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.button("Schliessen").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        } else if ui.button("Installieren").clicked() {
            match install() {
                Ok(msg) => {
                    self.status = msg;
                    self.installed = true;
                }
                Err(e) => self.status = format!("Fehler: {e}"),
            }
        }
        Self::footer(ui);
    }

    fn putz_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading(format!("{APP} – Frühjahrsputz"));
        ui.add_space(4.0);
        self.update_ui(ui);
        ui.add_enabled_ui(!self.running, |ui| {
            ui.checkbox(&mut self.opts.update, "Programme aktualisieren (winget)");
            ui.checkbox(&mut self.opts.downloads, "Downloads älter als 3 Monate in den Papierkorb");
            ui.checkbox(&mut self.opts.temp, "Temp-Ordner säubern");
            ui.checkbox(&mut self.opts.storage_sense, "Speicheroptimierung einschalten");
            ui.checkbox(&mut self.opts.dism, "Windows-Komponenten bereinigen (DISM)");
            ui.checkbox(&mut self.opts.close_apps, "Offene Programme schliessen (ausser Terminal und Claude)");
            ui.checkbox(&mut self.opts.recycle, "Papierkorb leeren – endgültig!");
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.running, egui::Button::new("Starten")).clicked() {
                self.start();
            }
            if self.reboot_needed && !self.running && ui.button("Jetzt neu starten").clicked() {
                let _ = Command::new("shutdown").args(["/r", "/t", "30"]).spawn();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if ui.button("Schliessen").clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .max_height(230.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.log {
                    ui.monospace(line);
                }
            });
        if self.running {
            ui.label("läuft …");
        }
        Self::footer(ui);
    }
}

impl eframe::App for PutzApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        if self.schliessen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.running {
            ctx.request_repaint();
        }
        egui::CentralPanel::default().show(ctx, |ui| match self.mode {
            Mode::Installer => self.installer_ui(ui, ctx),
            Mode::Putz => self.putz_ui(ui, ctx),
        });
    }
}

fn main() -> eframe::Result<()> {
    let mode = if is_installed_copy() { Mode::Putz } else { Mode::Installer };
    // Alte Version nur direkt nach einem Update entfernen (nicht bei jedem Start)
    if std::env::args().any(|a| a == updater::NACH_UPDATE_ARG) && is_installed_copy() {
        updater::aufraeumen(&install_dir());
    }
    let size = match mode {
        Mode::Installer => [520.0, 300.0],
        Mode::Putz => [620.0, 600.0],
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        APP,
        options,
        Box::new(move |_cc| Ok(Box::new(PutzApp::new(mode)))),
    )
}
