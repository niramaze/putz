// Update-Modul (wiederverwendbar): holt eine Versionsliste von der Webseite,
// lädt eine gewählte Version per HTTPS, prüft die SHA-256-Prüfsumme und tauscht die .exe aus.
// Der Nutzer muss jeden Download selbst anstossen – es wird nie automatisch installiert.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Adresse der Versionsliste auf deiner Webseite. Vor dem ersten Einsatz anpassen.
pub const VERSION_URL: &str = "https://niramaze.ch/downloads/putz/versionen.json";

/// Startargument, das die frisch installierte Version beim ersten Start mitbekommt.
pub const NACH_UPDATE_ARG: &str = "--nach-update";

#[derive(Deserialize, Clone, Debug)]
pub struct Release {
    pub version: String,
    pub datum: String,
    pub url: String,
    pub sha256: String,
    pub notizen: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Manifest {
    pub neueste: String,
    pub versionen: Vec<Release>,
}

fn version_teile(s: &str) -> Vec<u64> {
    s.trim_start_matches('v')
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

pub fn ist_neuer(a: &str, b: &str) -> bool {
    version_teile(a) > version_teile(b)
}

pub fn lade_manifest() -> Result<Manifest, String> {
    if VERSION_URL.contains("DEINE-WEBSEITE") {
        return Err("Update-Adresse ist noch nicht eingerichtet (VERSION_URL in updater.rs).".into());
    }
    let body = ureq::get(VERSION_URL)
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("Verbindung fehlgeschlagen: {e}"))?
        .into_string()
        .map_err(|e| format!("Antwort nicht lesbar: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("Versionsliste ungültig: {e}"))
}

const MAX_GROESSE: u64 = 200 * 1024 * 1024; // 200 MB

/// Lädt eine Version herunter und prüft die Prüfsumme. Gibt den Pfad der temporären Datei zurück.
/// Weiterleitungen werden nicht gefolgt: Die Download-Adresse muss direkt auf die Datei zeigen.
pub fn lade_verifiziert(rel: &Release) -> Result<PathBuf, String> {
    if !rel.url.starts_with("https://") {
        return Err("Nur HTTPS-Downloads sind erlaubt.".into());
    }
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(300))
        .build();
    let resp = agent
        .get(&rel.url)
        .call()
        .map_err(|e| format!("Download fehlgeschlagen: {e}"))?;
    if resp.status() != 200 {
        return Err(format!("Download-Adresse antwortet mit Status {}.", resp.status()));
    }

    let mut bytes = Vec::new();
    resp.into_reader()
        .take(MAX_GROESSE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Download unterbrochen: {e}"))?;
    if bytes.len() as u64 > MAX_GROESSE {
        return Err("Datei ist zu gross – Download verworfen.".into());
    }

    let hash = format!("{:x}", Sha256::digest(&bytes));
    if !hash.eq_ignore_ascii_case(rel.sha256.trim()) {
        return Err("Prüfsumme stimmt nicht – Download wurde verworfen.".into());
    }
    let pfad = std::env::temp_dir().join(format!("putz-{}-{}.exe", rel.version, std::process::id()));
    std::fs::write(&pfad, &bytes).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    Ok(pfad)
}

/// Ersetzt die installierte .exe in drei Schritten, mit Rückbau:
/// 1. neue Datei neben das Ziel kopieren, 2. alte Datei zu putz.alt.exe umbenennen,
/// 3. neue Datei an den Zielnamen setzen und starten. Schlägt etwas fehl, wird die alte Version zurückgesetzt.
pub fn ersetze_und_starte(neu: &Path, ziel: &Path) -> Result<(), String> {
    let alt = ziel.with_file_name("putz.alt.exe");
    let bereit = ziel.with_file_name("putz.neu.exe");
    let _ = std::fs::remove_file(&bereit);
    std::fs::copy(neu, &bereit).map_err(|e| format!("Neue Version kopieren fehlgeschlagen: {e}"))?;

    std::fs::rename(ziel, &alt).map_err(|e| {
        let _ = std::fs::remove_file(&bereit);
        format!("Alte Version nicht umbenennbar: {e}")
    })?;
    if let Err(e) = std::fs::rename(&bereit, ziel) {
        let _ = std::fs::rename(&alt, ziel);
        return Err(format!("Neue Version einsetzen fehlgeschlagen: {e}"));
    }
    if let Err(e) = std::process::Command::new(ziel).arg(NACH_UPDATE_ARG).spawn() {
        let _ = std::fs::rename(ziel, &bereit);
        let _ = std::fs::rename(&alt, ziel);
        return Err(format!("Neue Version nicht startbar, alte Version wiederhergestellt: {e}"));
    }
    Ok(())
}

/// Räumt Reste des letzten Updates auf (nur direkt nach einem Update aufgerufen).
pub fn aufraeumen(ziel_dir: &Path) {
    let _ = std::fs::remove_file(ziel_dir.join("putz.alt.exe"));
    let _ = std::fs::remove_file(ziel_dir.join("putz.neu.exe"));
}
