//! `porumbel check-update` from the command line, against a stand-in `curl`: no network.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A folder holding a `curl` that prints `reply` (body, newline, status) or fails.
fn fake_curl(tag: &str, script: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("porumbel-cu-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    std::fs::write(&curl, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn check_update(dir: &PathBuf) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_porumbel"))
        .arg("check-update")
        .arg("--config")
        .arg(dir.join("porumbel.conf"))
        .env("PATH", dir)
        .output()
        .unwrap();
    assert!(
        !dir.join("porumbel.conf").exists(),
        "asking for a new version must not create a settings file"
    );
    out
}

#[test]
fn a_newer_release_is_reported_with_the_releases_page() {
    let dir = fake_curl(
        "new",
        "printf '%s\\n%s' '[{\"tag_name\":\"v999.0.0\",\"draft\":false}]' 200",
    );
    let out = check_update(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let (text, err) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(out.status.success(), "{err}");
    assert!(
        err.contains("api.github.com") && err.contains("IP address"),
        "{err}"
    );
    assert!(
        text.contains("Version 999.0.0 is available: https://github.com/chiuta/PORUMBEL/releases"),
        "{text}"
    );
}

#[test]
fn without_internet_it_says_so_and_fails() {
    let dir = fake_curl(
        "off",
        "echo 'curl: (6) Could not resolve host: api.github.com' >&2; exit 6",
    );
    let out = check_update(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains("cannot check for a new version") && err.contains("Could not resolve host"),
        "{err}"
    );
}
