#![allow(clippy::field_reassign_with_default, clippy::ptr_arg)]
//! The "works by itself" parts: archiving, rotating log, ADB auto-detection and
//! reconnection, unplugging, rejected files, hand-over to a running LegatorOCR window.

use porumbel::config::Config;
use porumbel::hub::Hub;
use porumbel::util;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "porumbel-auto-{tag}-{}-{}",
        std::process::id(),
        util::hex(&util::random_bytes(4))
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn cfg(inbox: &PathBuf) -> Config {
    let mut c = Config::default();
    c.inbox = inbox.clone();
    c.token = "s3cret-token".into();
    c.bind = "127.0.0.1".into();
    c.port = 0;
    c.session_gap = 3600;
    c.verify_content = false;
    c.notify = false; // never pop up windows from tests
    c
}

fn make_session(inbox: &PathBuf, name: &str, age_days: u64) {
    let d = inbox.join(name);
    fs::create_dir_all(&d).unwrap();
    let f = d.join("IMG_1.jpg");
    fs::write(&f, b"x").unwrap();
    let t = SystemTime::now() - Duration::from_secs(age_days * 86_400);
    fs::File::options()
        .write(true)
        .open(&f)
        .unwrap()
        .set_modified(t)
        .unwrap();
}

#[test]
fn archive_moves_only_opened_old_sessions() {
    let root = tmpdir("arch");
    let inbox = root.join("inbox");
    let hub = Hub::new(cfg(&inbox)).unwrap();
    make_session(&inbox, "2026-01-01_10-00-00", 60); // old, opened
    make_session(&inbox, "2026-01-02_10-00-00", 60); // old, never opened
    make_session(&inbox, "2026-11-20_10-00-00", 2); // recent, opened
    hub.mark_opened("2026-01-01_10-00-00");
    hub.mark_opened("2026-11-20_10-00-00");

    assert!(hub.archive_old(0).is_empty(), "0 days = never");
    let moved = hub.archive_old(30);
    assert_eq!(moved, ["2026-01-01_10-00-00"]);
    assert!(inbox
        .join("archive/2026-01-01_10-00-00/IMG_1.jpg")
        .is_file());
    assert!(inbox.join("2026-01-02_10-00-00").is_dir(), "unopened stays");
    assert!(inbox.join("2026-11-20_10-00-00").is_dir(), "recent stays");
    // the archive is not a session, and cannot be opened as one
    let names: Vec<_> = hub.sessions().into_iter().map(|s| s.name).collect();
    assert!(!names.iter().any(|n| n == "archive"), "{names:?}");
    assert!(hub.session_dir("archive").is_none());
    // a second run moves nothing more; a name clash in the archive gets a suffix
    assert!(hub.archive_old(30).is_empty());
    make_session(&inbox, "2026-01-01_10-00-00", 60);
    hub.mark_opened("2026-01-01_10-00-00");
    assert_eq!(hub.archive_old(30).len(), 1);
    assert!(inbox.join("archive/2026-01-01_10-00-00-2").is_dir());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn log_file_rotates_and_can_be_switched_off() {
    let root = tmpdir("log");
    let inbox = root.join("inbox");
    let hub = Hub::new(cfg(&inbox)).unwrap();
    let line = "x".repeat(900);
    for _ in 0..4600 {
        hub.log(&line);
    }
    let state = inbox.join(".porumbel");
    assert!(state.join("porumbel.log").is_file());
    assert!(state.join("porumbel.log.1").is_file(), "rotated");
    assert!(
        fs::metadata(state.join("porumbel.log")).unwrap().len() < 1_100_000,
        "the active file stays near the limit"
    );
    assert!(
        !state.join("porumbel.log.4").exists(),
        "at most three old files"
    );

    let mut c = cfg(&root.join("inbox2"));
    c.log_file = false;
    let hub = Hub::new(c).unwrap();
    hub.log("nothing on disk");
    assert!(!root.join("inbox2/.porumbel/porumbel.log").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_installation_id_is_stable() {
    let root = tmpdir("id");
    let inbox = root.join("inbox");
    let a = Hub::new(cfg(&inbox)).unwrap().id.clone();
    let b = Hub::new(cfg(&inbox)).unwrap().id.clone();
    assert_eq!(a.len(), 8);
    assert_eq!(a, b);
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
mod phone {
    use super::*;
    use porumbel::adb;
    use std::collections::HashMap;
    use std::os::unix::fs::PermissionsExt;

    fn exec(path: &PathBuf, text: &str) {
        fs::write(path, text).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A pretend `adb`. `FOUND` answers the folder search; every call is appended to `calls.log`;
    /// the phone is "connected" when the file `plugged` exists; `adb connect` plugs it in.
    fn fake_adb(root: &PathBuf, found: &str) -> String {
        let shim = root.join("shim");
        fs::create_dir_all(&shim).unwrap();
        exec(
            &shim.join("stat"),
            "#!/bin/sh\nshift 2\nfor f in \"$@\"; do printf '%s %s\\n' \"$(wc -c < \"$f\" | tr -d ' ')\" \"$f\"; done\n",
        );
        let p = root.join("adb");
        exec(
            &p,
            &format!(
                "#!/bin/sh\nPATH='{shim}':\"$PATH\"\necho \"$@\" >> '{log}'\nwhile [ \"$1\" = \"-s\" ]; do shift 2; done\n\
                 case \"$1\" in\n\
                 devices) if [ -f '{plug}' ]; then printf 'List of devices attached\\nFAKE123\\tdevice\\n\\n'; else printf 'List of devices attached\\n\\n'; fi;;\n\
                 connect) touch '{plug}'; echo \"connected to $2\";;\n\
                 shell) shift; case \"$1\" in *opencamera*) echo '{found}';; find*) o=$(sh -c \"$1\") || exit $?; echo \"$o\" | sort -r;; *) sh -c \"$1\";; esac;;\n\
                 pull) cp \"$2\" \"$3\";;\n\
                 *) exit 1;;\nesac\n",
                shim = shim.display(),
                log = root.join("calls.log").display(),
                plug = root.join("plugged").display(),
                found = found,
            ),
        );
        p.display().to_string()
    }

    fn calls(root: &PathBuf) -> String {
        fs::read_to_string(root.join("calls.log")).unwrap_or_default()
    }

    #[test]
    fn open_camera_folder_is_found_when_the_setting_is_wrong() {
        let root = tmpdir("detect");
        let phone = root.join("storage/DCIM/Open Camera");
        fs::create_dir_all(&phone).unwrap();
        fs::write(root.join("plugged"), b"").unwrap();
        let mut c = cfg(&root.join("inbox"));
        c.adb = true;
        c.adb_all = true;
        c.adb_path = fake_adb(&root, &phone.display().to_string());
        c.phone_dir = root.join("no/such/folder").display().to_string();
        let hub = Hub::new(c).unwrap();
        fs::write(phone.join("IMG_20261114_135501.jpg"), b"photo").unwrap();
        let mut prev = HashMap::new();
        adb::pass(&hub, &mut prev).unwrap();
        adb::pass(&hub, &mut prev).unwrap();
        assert_eq!(hub.phone_dir(), phone.display().to_string());
        assert_eq!(hub.sessions().len(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn phone_dir_auto_means_search() {
        let root = tmpdir("auto");
        let phone = root.join("sd/OpenCamera");
        fs::create_dir_all(&phone).unwrap();
        fs::write(root.join("plugged"), b"").unwrap();
        let mut c = cfg(&root.join("inbox"));
        c.adb_path = fake_adb(&root, &phone.display().to_string());
        c.phone_dir = "auto".into();
        let hub = Hub::new(c).unwrap();
        assert_eq!(adb::list_remote(&hub).unwrap().len(), 0);
        assert_eq!(hub.phone_dir(), phone.display().to_string());
        // nothing found at all: a clear message, not a crash
        let root2 = tmpdir("auto2");
        fs::write(root2.join("plugged"), b"").unwrap();
        let mut c = cfg(&root2.join("inbox"));
        c.adb_path = fake_adb(&root2, "");
        c.phone_dir = "auto".into();
        let hub = Hub::new(c).unwrap();
        assert!(adb::list_remote(&hub).unwrap_err().contains("not found"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(root2);
    }

    #[test]
    fn wifi_debugging_reconnects_by_itself() {
        let root = tmpdir("conn");
        let phone = root.join("cam");
        fs::create_dir_all(&phone).unwrap();
        let mut c = cfg(&root.join("inbox"));
        c.adb_path = fake_adb(&root, "");
        c.phone_dir = phone.display().to_string();
        c.adb_connect = "192.168.1.50:37123".into();
        let hub = Hub::new(c).unwrap();
        // no phone at first: `adb connect` is tried, then the pass goes on
        adb::pass(&hub, &mut HashMap::new()).unwrap();
        assert!(calls(&root).contains("connect 192.168.1.50:37123"));
        let _ = fs::remove_dir_all(root);

        // a value that looks like an option is never passed to adb
        let root = tmpdir("conn2");
        let mut c = cfg(&root.join("inbox"));
        c.adb_path = fake_adb(&root, "");
        c.adb_connect = "-s evil".into();
        let hub = Hub::new(c).unwrap();
        assert!(adb::pass(&hub, &mut HashMap::new()).is_err());
        assert!(!calls(&root).contains("connect"), "{}", calls(&root));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unplugging_ends_the_session_at_once() {
        let root = tmpdir("unplug");
        let inbox = root.join("inbox");
        let hub = Hub::new(cfg(&inbox)).unwrap();
        let tmp = hub.tmp_path("part");
        fs::write(&tmp, b"photo").unwrap();
        hub.ingest(&tmp, "IMG_20261114_135501.jpg", "test").unwrap();
        assert!(hub.tick().is_none(), "the session is still running");
        let mut connected = true;
        adb::handle_result(&hub, &mut connected, Err("adb did not answer".into()));
        assert!(connected, "a timeout is not an unplug");
        assert!(hub.tick().is_none());
        adb::handle_result(&hub, &mut connected, Err("no phone connected".into()));
        assert!(!connected);
        assert_eq!(hub.tick().as_deref(), Some("2026-11-14_13-55-01"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_fake_image_is_pulled_once_not_every_poll() {
        let root = tmpdir("reject");
        let phone = root.join("cam");
        fs::create_dir_all(&phone).unwrap();
        fs::write(root.join("plugged"), b"").unwrap();
        let mut c = cfg(&root.join("inbox"));
        c.verify_content = true;
        c.adb_path = fake_adb(&root, "");
        c.phone_dir = phone.display().to_string();
        c.adb_all = true;
        let hub = Hub::new(c).unwrap();
        fs::write(phone.join("fake.jpg"), b"#!/bin/sh\necho not a picture\n").unwrap();
        let mut prev = HashMap::new();
        for _ in 0..5 {
            adb::pass(&hub, &mut prev).unwrap();
        }
        let pulls = calls(&root)
            .lines()
            .filter(|l| l.starts_with("pull"))
            .count();
        assert_eq!(pulls, 1, "{}", calls(&root));
        assert!(hub.sessions().is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_batch_is_filed_oldest_first() {
        let root = tmpdir("order");
        let phone = root.join("cam");
        fs::create_dir_all(&phone).unwrap();
        fs::write(root.join("plugged"), b"").unwrap();
        let mut c = cfg(&root.join("inbox"));
        c.adb_path = fake_adb(&root, "");
        c.phone_dir = phone.display().to_string();
        c.adb_all = true;
        let hub = Hub::new(c).unwrap();
        for n in ["135524", "135501", "135512"] {
            fs::write(phone.join(format!("IMG_20261114_{n}.jpg")), n).unwrap();
        }
        let mut prev = HashMap::new();
        adb::pass(&hub, &mut prev).unwrap();
        adb::pass(&hub, &mut prev).unwrap();
        let s = hub.sessions();
        assert_eq!(s.len(), 1);
        assert_eq!(
            s[0].name, "2026-11-14_13-55-01",
            "named after the first photo taken"
        );
        assert_eq!(s[0].count, 3);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reuse_mode_passes_the_flag_first() {
        use porumbel::config::LaunchMode;
        let root = tmpdir("reuse");
        let out = root.join("args.txt");
        let l = root.join("legatorocr-gui");
        exec(
            &l,
            &format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n", out.display()),
        );
        let mut c = cfg(&root.join("inbox"));
        c.launch = Some(l.display().to_string());
        c.launch_args = vec!["--demo".into()];
        c.launch_mode = LaunchMode::Reuse;
        let dir = root.join("session");
        fs::create_dir_all(&dir).unwrap();
        porumbel::launch::open_session(&c, &dir).unwrap();
        for _ in 0..50 {
            if out.exists() && fs::metadata(&out).map(|m| m.len() > 0).unwrap_or(false) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let args: Vec<String> = fs::read_to_string(&out)
            .unwrap()
            .lines()
            .map(String::from)
            .collect();
        assert_eq!(args[0], "--reuse");
        assert_eq!(args[1], "--demo");
        assert_eq!(args[2], dir.display().to_string());
        let _ = fs::remove_dir_all(root);
    }
}
