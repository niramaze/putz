// Baut Versionsinfo mit Name, Autor und Copyright in die .exe ein (Dateieigenschaften → Details).
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        // Kein eigenes Manifest: Die Admin-Abfrage kommt über die Verknüpfung „Als Administrator ausführen“.
        res.set("ProductName", "Putz");
        res.set("FileDescription", "Putz – Frühjahrsputz für Windows");
        res.set("CompanyName", "niramaze");
        res.set("LegalCopyright", "© 2026 niramaze · MIT License · https://github.com/niramaze · https://niramaze.ch");
        res.set("OriginalFilename", "putz.exe");
        res.compile().expect("Windows-Ressourcen konnten nicht eingebaut werden");
    }
}
