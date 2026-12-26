//! PORUMBEL — carries photos from Open Camera on the phone into a folder on the
//! computer and hands them to LegatorOCR.

#![allow(clippy::field_reassign_with_default)]

pub mod adb;
pub mod config;
pub mod discover;
pub mod doctor;
pub mod hub;
pub mod install;
pub mod launch;
pub mod notify;
pub mod qr;
pub mod server;
pub mod update;
pub mod util;
pub mod watch;

use hub::Hub;

/// Open a session folder in LegatorOCR and remember that it was opened.
pub fn open_named(hub: &Hub, name: &str) -> Result<String, String> {
    let dir = hub
        .session_dir(name)
        .ok_or_else(|| format!("no such session: {name}"))?;
    match launch::open_session(&hub.cfg, &dir) {
        Ok(msg) => {
            hub.mark_opened(name);
            hub.log(&msg);
            if launch::find_legator(&hub.cfg).is_some() {
                let n = count_images(&dir, &hub.cfg.extensions);
                hub.notify("session", notify::Msg::Ready(n), 0);
            } else {
                hub.notify("no-legator", notify::Msg::NoLegator, 3600);
            }
            Ok(msg)
        }
        Err(e) => {
            hub.log(format!("cannot open {name}: {e}"));
            Err(e)
        }
    }
}

fn count_images(dir: &std::path::Path, exts: &[String]) -> usize {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| util::has_ext_in(&e.file_name().to_string_lossy(), exts))
                .count()
        })
        .unwrap_or(0)
}
