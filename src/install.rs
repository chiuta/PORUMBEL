//! `porumbel install` / `porumbel uninstall` — start PORUMBEL when the user logs in.
//!
//! * Linux: an XDG autostart entry (works in every desktop environment, and the program then
//!   runs inside the graphical session, which LegatorOCR needs; a systemd unit for people who
//!   prefer one is in `contrib/`).
//! * macOS: a launchd agent in `~/Library/LaunchAgents`.
//! * Windows: a scheduled task that runs at logon, for the current user, no administrator rights.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const LABEL: &str = "ro.trom.porumbel";
pub const TASK: &str = "PORUMBEL";

fn absolute(p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    }
}

/// Quote one argument for the `Exec=` line of a desktop entry (Desktop Entry spec §Exec).
pub fn desktop_quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            // the spec asks for a backslash before these, and the file format doubles every backslash
            '"' | '`' | '$' | '\\' => {
                o.push_str("\\\\");
                o.push(c);
            }
            '%' => o.push_str("%%"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}

pub fn render_desktop(exe: &Path, conf: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=PORUMBEL\nComment=Open Camera photos to LegatorOCR\n\
         Exec={} --config {}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        desktop_quote(&exe.to_string_lossy()),
        desktop_quote(&conf.to_string_lossy())
    )
}

fn xml(s: &str) -> String {
    crate::util::xml_escape(s)
}

pub fn render_plist(exe: &Path, conf: &Path) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>{LABEL}</string>\n  <key>ProgramArguments</key>\n  <array>\n    <string>{}</string>\n    <string>--config</string>\n    <string>{}</string>\n  </array>\n  <key>RunAtLoad</key><true/>\n  <key>KeepAlive</key><true/>\n  <key>ProcessType</key><string>Interactive</string>\n</dict>\n</plist>\n",
        xml(&exe.to_string_lossy()),
        xml(&conf.to_string_lossy())
    )
}

/// Arguments for `schtasks` that create the logon task.
pub fn schtasks_create_args(exe: &Path, conf: &Path) -> Vec<String> {
    vec![
        "/Create".into(),
        "/TN".into(),
        TASK.into(),
        "/TR".into(),
        format!(
            "\"{}\" --background --config \"{}\"",
            exe.display(),
            conf.display()
        ),
        "/SC".into(),
        "ONLOGON".into(),
        "/RL".into(),
        "LIMITED".into(),
        "/F".into(),
    ]
}

fn run(prog: &str, args: &[String]) -> Result<String, String> {
    let out = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{prog}: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if out.status.success() {
        Ok(text.trim().to_string())
    } else {
        Err(format!("{prog} failed: {}", text.trim()))
    }
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| crate::config::home_dir().join(".config"))
}

pub fn desktop_file() -> PathBuf {
    config_home().join("autostart").join("porumbel.desktop")
}

pub fn plist_file() -> PathBuf {
    crate::config::home_dir()
        .join("Library")
        .join("LaunchAgents")
        .join(format!("{LABEL}.plist"))
}

fn write_private(path: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Linux part, with the target file given so that tests can use a temporary folder.
pub fn install_desktop(file: &Path, exe: &Path, conf: &Path) -> Result<String, String> {
    write_private(file, &render_desktop(exe, conf))?;
    Ok(format!("autostart entry written: {}", file.display()))
}

pub fn install(conf: &Path) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let conf = absolute(conf);
    if cfg!(windows) {
        run("schtasks", &schtasks_create_args(&exe, &conf))?;
        Ok(format!(
            "scheduled task {TASK} created: PORUMBEL starts when you log in"
        ))
    } else if cfg!(target_os = "macos") {
        let file = plist_file();
        write_private(&file, &render_plist(&exe, &conf))?;
        let f = file.to_string_lossy().to_string();
        let _ = run("launchctl", &["unload".into(), f.clone()]);
        run("launchctl", &["load".into(), "-w".into(), f])?;
        Ok(format!(
            "launch agent installed and started: {}",
            file.display()
        ))
    } else {
        install_desktop(&desktop_file(), &exe, &conf).map(|m| {
            format!(
                "{m}\nPORUMBEL starts at your next login (run `porumbel` now to start it already)"
            )
        })
    }
}

pub fn uninstall() -> Result<String, String> {
    if cfg!(windows) {
        run(
            "schtasks",
            &["/Delete".into(), "/TN".into(), TASK.into(), "/F".into()],
        )?;
        Ok(format!("scheduled task {TASK} removed"))
    } else if cfg!(target_os = "macos") {
        let file = plist_file();
        let _ = run(
            "launchctl",
            &["unload".into(), file.to_string_lossy().to_string()],
        );
        match std::fs::remove_file(&file) {
            Ok(()) => Ok("launch agent removed".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok("it was not installed".into()),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    } else {
        let file = desktop_file();
        match std::fs::remove_file(&file) {
            Ok(()) => Ok(format!("autostart entry removed: {}", file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok("it was not installed".into()),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }
}

pub fn is_installed() -> bool {
    if cfg!(windows) {
        run("schtasks", &["/Query".into(), "/TN".into(), TASK.into()]).is_ok()
    } else if cfg!(target_os = "macos") {
        plist_file().exists()
    } else {
        desktop_file().exists()
    }
}

/// On Windows, a program started at logon should not leave a console window open.
#[cfg(windows)]
pub fn detach_console() {
    extern "system" {
        fn FreeConsole() -> i32;
    }
    unsafe {
        FreeConsole();
    }
}

#[cfg(not(windows))]
pub fn detach_console() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_quotes_awkward_paths() {
        let t = render_desktop(
            Path::new("/home/a b/$HOME/porumbel"),
            Path::new("/home/a b/c\"d.conf"),
        );
        assert!(t.contains(
            "Exec=\"/home/a b/\\\\$HOME/porumbel\" --config \"/home/a b/c\\\\\"d.conf\""
        ));
        assert!(t.starts_with("[Desktop Entry]\n"));
        assert!(t.contains("Terminal=false"));
        assert_eq!(desktop_quote("100%"), "\"100%%\"");
    }

    #[test]
    fn plist_escapes_xml() {
        let t = render_plist(Path::new("/a&b/porumbel"), Path::new("/c<d>.conf"));
        assert!(t.contains("/a&amp;b/porumbel"));
        assert!(t.contains("/c&lt;d&gt;.conf"));
        assert!(!t.contains("<d>"));
    }

    #[test]
    fn schtasks_arguments() {
        let a = schtasks_create_args(
            Path::new("C:\\Tools\\porumbel.exe"),
            Path::new("C:\\p.conf"),
        );
        assert_eq!(a[0], "/Create");
        assert!(a.contains(&"ONLOGON".to_string()));
        let tr = a.iter().position(|x| x == "/TR").unwrap();
        assert_eq!(
            a[tr + 1],
            "\"C:\\Tools\\porumbel.exe\" --background --config \"C:\\p.conf\""
        );
    }

    #[test]
    fn install_writes_and_overwrites_the_entry() {
        let d = std::env::temp_dir().join(format!("porumbel-inst-{}", std::process::id()));
        let f = d.join("autostart").join("porumbel.desktop");
        install_desktop(&f, Path::new("/bin/porumbel"), Path::new("/x/p.conf")).unwrap();
        install_desktop(&f, Path::new("/opt/porumbel"), Path::new("/x/p.conf")).unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains("/opt/porumbel") && !t.contains("/bin/porumbel"));
        let _ = std::fs::remove_dir_all(d);
    }
}
