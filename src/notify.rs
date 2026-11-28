//! Desktop notifications through what the operating system already has (no libraries):
//! `notify-send` (Linux), `osascript` (macOS), PowerShell balloon tip (Windows).
//! Texts are available in the eight languages of the program.

use std::process::{Command, Stdio};

pub const LANGS: [&str; 8] = ["ro", "en", "fr", "it", "es", "pt", "de", "hu"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// a session is complete: `n` photos
    Ready(usize),
    /// ADB: the phone has not authorised this computer
    AdbUnauthorized,
    /// ADB: the phone was unplugged
    AdbLost,
    /// `n` photos could not be copied from the phone
    Missing(usize),
    /// LegatorOCR was not found, the folder was opened instead
    NoLegator,
    /// free text from an error (already sanitised by the caller)
    Problem(String),
}

/// The language to use: the setting, else `LANG`/`LC_ALL`/`LANGUAGE`, else English.
pub fn resolve_lang(setting: &str) -> &'static str {
    let pick = |s: &str| {
        let two: String = s
            .trim()
            .chars()
            .take(2)
            .collect::<String>()
            .to_ascii_lowercase();
        LANGS.iter().copied().find(|l| *l == two)
    };
    if setting != "auto" {
        return pick(setting).unwrap_or("en");
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if let Some(l) = pick(&v) {
                return l;
            }
        }
    }
    "en"
}

pub fn text(lang: &str, m: &Msg) -> String {
    let i = LANGS.iter().position(|l| *l == lang).unwrap_or(1);
    match m {
        Msg::Ready(n) => {
            let t = [
                "fotografii primite — se deschide LegatorOCR",
                "photos received — opening LegatorOCR",
                "photos reçues — ouverture de LegatorOCR",
                "foto ricevute — apertura di LegatorOCR",
                "fotos recibidas — abriendo LegatorOCR",
                "fotos recebidas — a abrir o LegatorOCR",
                "Fotos empfangen — LegatorOCR wird geöffnet",
                "fotó érkezett — megnyílik a LegatorOCR",
            ];
            format!("{n} {}", t[i])
        }
        Msg::AdbUnauthorized => [
            "Telefon neautorizat: acceptați depanarea USB pe telefon",
            "Phone not authorised: accept the USB debugging prompt on the phone",
            "Téléphone non autorisé : acceptez le débogage USB sur le téléphone",
            "Telefono non autorizzato: accettate il debug USB sul telefono",
            "Teléfono no autorizado: acepte la depuración USB en el teléfono",
            "Telefone não autorizado: aceite a depuração USB no telefone",
            "Handy nicht autorisiert: USB-Debugging am Handy bestätigen",
            "A telefon nincs engedélyezve: fogadja el az USB-hibakeresést a telefonon",
        ][i]
            .to_string(),
        Msg::AdbLost => [
            "Telefonul a fost deconectat",
            "Phone disconnected",
            "Téléphone déconnecté",
            "Telefono scollegato",
            "Teléfono desconectado",
            "Telefone desligado",
            "Handy getrennt",
            "A telefon leválasztva",
        ][i]
            .to_string(),
        Msg::Missing(n) => {
            let t = [
                "fotografii nu au putut fi copiate de pe telefon",
                "photos could not be copied from the phone",
                "photos n'ont pas pu être copiées depuis le téléphone",
                "foto non si sono potute copiare dal telefono",
                "fotos no se pudieron copiar del teléfono",
                "fotos não puderam ser copiadas do telefone",
                "Fotos konnten nicht vom Handy kopiert werden",
                "fotót nem sikerült átmásolni a telefonról",
            ];
            format!("{n} {}", t[i])
        }
        Msg::NoLegator => [
            "LegatorOCR nu a fost găsit; s-a deschis folderul",
            "LegatorOCR not found; the folder was opened instead",
            "LegatorOCR introuvable ; le dossier a été ouvert à la place",
            "LegatorOCR non trovato; è stata aperta la cartella",
            "LegatorOCR no encontrado; se abrió la carpeta",
            "LegatorOCR não encontrado; a pasta foi aberta",
            "LegatorOCR nicht gefunden; stattdessen wurde der Ordner geöffnet",
            "A LegatorOCR nem található; a mappa nyílt meg helyette",
        ][i]
            .to_string(),
        Msg::Problem(s) => s.clone(),
    }
}

/// Keep a notification body to one short, printable line.
pub fn clean(s: &str) -> String {
    let one: String = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    one.chars().take(200).collect()
}

/// The command that shows `title`/`body`. Text goes in as arguments or environment
/// variables, never into a script, so a hostile file name cannot become code.
pub fn command(title: &str, body: &str) -> Option<Command> {
    let (title, body) = (clean(title), clean(body));
    if cfg!(target_os = "macos") {
        let mut c = Command::new("osascript");
        c.args([
            "-e",
            "on run argv",
            "-e",
            "display notification (item 2 of argv) with title (item 1 of argv)",
            "-e",
            "end run",
        ])
        .arg(&title)
        .arg(&body);
        Some(c)
    } else if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "Add-Type -AssemblyName System.Windows.Forms,System.Drawing;\
             $n=New-Object System.Windows.Forms.NotifyIcon;\
             $n.Icon=[System.Drawing.SystemIcons]::Information;$n.Visible=$true;\
             $n.ShowBalloonTip(8000,$env:PORUMBEL_T,$env:PORUMBEL_B,[System.Windows.Forms.ToolTipIcon]::Info);\
             Start-Sleep 9;$n.Dispose()",
        ])
        .env("PORUMBEL_T", &title)
        .env("PORUMBEL_B", &body);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000);
        }
        Some(c)
    } else {
        let mut c = Command::new("notify-send");
        c.args(["-a", "PORUMBEL", "--", &title, &body]);
        Some(c)
    }
}

/// Fire and forget; a missing tool is not an error.
pub fn send(title: &str, body: &str) {
    if let Some(mut c) = command(title, body) {
        c.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Ok(mut child) = c.spawn() {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_message() {
        for l in LANGS {
            for m in [
                Msg::Ready(3),
                Msg::AdbUnauthorized,
                Msg::AdbLost,
                Msg::Missing(2),
                Msg::NoLegator,
            ] {
                let t = text(l, &m);
                assert!(t.len() > 8, "{l}: {t}");
            }
        }
        assert!(text("hu", &Msg::Ready(3)).starts_with("3 "));
    }

    #[test]
    fn language_choice() {
        assert_eq!(resolve_lang("de"), "de");
        assert_eq!(resolve_lang("fr_FR.UTF-8"), "fr");
        assert_eq!(resolve_lang("xx"), "en");
    }

    #[test]
    fn hostile_text_stays_data() {
        let c = command("T", "x\n\"; rm -rf ~; \"").unwrap();
        let args: Vec<_> = c
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        if cfg!(not(windows)) {
            // the text is a plain argument, control characters flattened
            assert!(args
                .iter()
                .any(|a| a.contains("rm -rf ~") && !a.contains('\n')));
        }
        assert_eq!(clean("a\u{7}b"), "a b");
    }
}
