use std::process::Command;

/// Launches common Windows desktop apps cleanly by alias or executable name.
pub fn launch_app(name: &str) -> anyhow::Result<String> {
    let key = name.trim().to_lowercase();
    let (label, target) = match key.as_str() {
        "photoshop" | "adobe photoshop" | "ফটোশপ" => ("Photoshop", "photoshop"),
        "word" | "winword" | "ms word" | "ওয়ার্ড" => ("Microsoft Word", "winword"),
        "excel" | "ms excel" | "এক্সেল" => ("Microsoft Excel", "excel"),
        "chrome" | "google chrome" | "ক্রোম" => ("Google Chrome", "chrome"),
        "notepad" => ("Notepad", "notepad"),
        "explorer" => ("File Explorer", "explorer"),
        other => (other, other),
    };

    #[cfg(target_os = "windows")]
    {
        // `cmd /C start "" <target>` resolves App Paths registry entries (Photoshop, Word, Excel, Chrome).
        Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()
            .map_err(|e| anyhow::anyhow!("{label} খোলা যায়নি: {e}"))?;
        Ok(label.to_string())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = target;
        let _ = Command::new("true");
        anyhow::bail!("{label} লঞ্চ শুধু Windows-এ কাজ করে।")
    }
}
