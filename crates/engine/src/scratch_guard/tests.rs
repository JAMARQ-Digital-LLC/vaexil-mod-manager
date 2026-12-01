//! Tests for the scratch guard. They never touch the real home folder, the
//! Keychain or the network: variables come from an injected getter, and the
//! only folders made are in the temp folder.

use super::*;

use std::sync::atomic::{AtomicUsize, Ordering};

use sha2::{Digest, Sha256};

const RELEASE: Identity = Identity {
    name: "Example",
    prefix: "EXAMPLE",
    release_id: "com.example.app",
    app_id: "com.example.app",
    legacy_folders: &["example-legacy"],
};
const DEV: Identity = Identity { app_id: "com.example.app.dev", ..RELEASE };

const SUPPORT: &str = "/Users/someone/Library/Application Support";

fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let pairs: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    move |key| pairs.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone())
}

fn platform(id: &str) -> PathBuf {
    Path::new(SUPPORT).join(id)
}

fn run(id: &Identity, pairs: &[(&str, &str)]) -> Result<Mode, String> {
    let data = platform(id.app_id);
    resolve(id, &env_of(pairs), &Platform { data_dir: &data, cache_dir: None }, false)
}

/// A fresh folder in the temp folder, removed on drop.
struct TestDir(PathBuf);

impl TestDir {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("scratch-guard-{name}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn text(&self, rest: &str) -> String {
        self.0.join(rest).to_string_lossy().into_owned()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch_mode(dir: &TestDir) -> Mode {
    let data = dir.text("data");
    run(&RELEASE, &[("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &data)]).unwrap()
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, base, out);
        } else {
            let rel = path.strip_prefix(base).unwrap();
            let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
            out.push(parts.join("/"));
        }
    }
}

#[test]
fn this_copy_matches_its_record() {
    let record = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scratch-guard.sha256"))
        .expect("scratch-guard.sha256 sits at the crate root beside src/scratch_guard");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("scratch_guard");
    let mut on_disk = Vec::new();
    files_under(&dir, &dir, &mut on_disk);
    on_disk.sort();
    let mut recorded = Vec::new();
    for line in record.lines().filter(|line| !line.trim().is_empty()) {
        let (hash, name) = line.split_once("  ").expect("each line is `<sha256>  <path>`");
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|_| panic!("{name} is in the record but missing"));
        let hex: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(hex, hash, "src/scratch_guard/{name} differs from its record");
        recorded.push(name.to_string());
    }
    assert_eq!(on_disk, recorded, "src/scratch_guard holds exactly the recorded files, sorted");
}

#[test]
fn identity_names_its_variables_and_dev_id() {
    assert_eq!(RELEASE.dev_id(), "com.example.app.dev");
    assert_eq!(RELEASE.var("DATA_DIR"), "EXAMPLE_DATA_DIR");
    assert!(!RELEASE.is_dev_build() && DEV.is_dev_build());
    let odd = Identity { app_id: "com.example.other", ..RELEASE };
    assert!(run(&odd, &[]).unwrap_err().contains("neither"));
}

#[test]
fn a_release_build_uses_its_platform_folder_the_keychain_and_the_network() {
    let mode = run(&RELEASE, &[]).unwrap();
    assert_eq!(mode.data_dir, platform("com.example.app"));
    assert_eq!((mode.secrets, mode.network), (Secrets::Keychain, Network::Live));
    assert!(!mode.scratch && !mode.dev && !mode.live_by_name && mode.cache_dir.is_none());
    assert!(live_effects_allowed(&mode));
}

#[test]
fn a_release_build_honours_the_data_dir() {
    let mode = run(&RELEASE, &[("EXAMPLE_DATA_DIR", "/srv/example")]).unwrap();
    assert_eq!(mode.data_dir, Path::new("/srv/example"));
    assert_eq!(mode.cache_dir.as_deref(), Some(Path::new("/srv/example/cache")));
}

#[test]
fn the_platform_cache_folder_is_used_when_no_data_dir_is_named() {
    let (data, cache) = (platform("com.example.app"), PathBuf::from("/Users/someone/Library/Caches/com.example.app"));
    let p = Platform { data_dir: &data, cache_dir: Some(&cache) };
    let mode = resolve(&RELEASE, &env_of(&[]), &p, false).unwrap();
    assert_eq!(mode.cache_dir, Some(cache));
}

#[test]
fn a_dev_build_has_its_own_folder_and_never_the_release_one() {
    let mode = run(&DEV, &[]).unwrap();
    assert_eq!(mode.data_dir, platform("com.example.app.dev"));
    assert!(mode.dev && !mode.scratch);
    assert!(!live_effects_allowed(&mode), "a dev build never makes live effects");
    let named = run(&DEV, &[("EXAMPLE_NETWORK", "live")]).unwrap();
    assert!(named.live_by_name && !live_effects_allowed(&named), "not even with NETWORK=live by name");

    let release = platform("com.example.app").to_string_lossy().into_owned();
    let legacy = Path::new(SUPPORT).join("example-legacy").join("db").to_string_lossy().into_owned();
    for dir in [release.as_str(), legacy.as_str(), "/srv/com.example.app/data"] {
        let why = run(&DEV, &[("EXAMPLE_DATA_DIR", dir)]).unwrap_err();
        assert!(why.contains("dev build refuses") && why.contains("installed Example"), "{dir}: {why}");
    }
    // The platform handing a dev build the release folder is refused too.
    let data = platform("com.example.app");
    let p = Platform { data_dir: &data, cache_dir: None };
    assert!(resolve(&DEV, &env_of(&[]), &p, false).is_err());
}

#[test]
fn choices_reject_values_not_on_the_list() {
    for (key, value) in [("EXAMPLE_SCRATCH", "yes"), ("EXAMPLE_SECRETS", "file"), ("EXAMPLE_NETWORK", "on")] {
        let why = run(&RELEASE, &[(key, value)]).unwrap_err();
        assert!(why.contains(key) && why.contains(value), "{why}");
    }
    let mode = run(&RELEASE, &[("EXAMPLE_SECRETS", " memory "), ("EXAMPLE_NETWORK", "offline")]).unwrap();
    assert_eq!((mode.secrets, mode.network), (Secrets::Memory, Network::Offline));
}

#[test]
fn scratch_needs_a_data_dir_and_refuses_the_keychain_and_the_network() {
    let dir = TestDir::new("scratch");
    let data = dir.text("data");
    assert!(run(&RELEASE, &[("EXAMPLE_SCRATCH", "1")]).unwrap_err().contains("needs EXAMPLE_DATA_DIR"));
    let keychain = [("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &data), ("EXAMPLE_SECRETS", "keychain")];
    assert!(run(&RELEASE, &keychain).unwrap_err().contains("Keychain"));
    let live = [("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &data), ("EXAMPLE_NETWORK", "live")];
    assert!(run(&RELEASE, &live).unwrap_err().contains("network"));
    let mode = scratch_mode(&dir);
    assert!(mode.scratch);
    assert_eq!((mode.secrets, mode.network), (Secrets::Memory, Network::Offline));
    assert!(!live_effects_allowed(&mode));
}

#[test]
fn scratch_refuses_real_folders_wherever_home_points() {
    for dir in [
        "/Users/someone/Library/Application Support/anything",
        "/Users/other/Library/Caches/anything",
        "/var/fake-home/Library/Application Support/x",
        "/home/someone/.config/jamarq/x",
        "/home/someone/.local/share/x",
        "/home/someone/.cache/x",
        "/C/Users/someone/AppData/Roaming/x",
        "/C/Users/someone/AppData/Local/x",
        "/srv/com.example.app",
        "/srv/example-legacy/inner",
    ] {
        let why = run(&RELEASE, &[("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", dir)]).unwrap_err();
        assert!(why.contains("EXAMPLE_SCRATCH=1 refuses"), "{dir}: {why}");
    }
}

#[test]
fn a_test_build_is_always_scratch() {
    let data = platform("com.example.app");
    let p = Platform { data_dir: &data, cache_dir: None };
    let mode = resolve(&RELEASE, &env_of(&[]), &p, true).unwrap();
    assert!(mode.scratch);
    assert_eq!((mode.secrets, mode.network), (Secrets::Memory, Network::Offline));
    assert!(is_inside(&mode.data_dir, &std::env::temp_dir()));
    assert!(!is_release_path(&RELEASE, &mode.data_dir));
    assert!(resolve(&RELEASE, &env_of(&[("EXAMPLE_SECRETS", "keychain")]), &p, true).is_err());
}

#[test]
fn scratch_paths_stay_inside_the_data_folder_or_the_temp_folder() {
    let dir = TestDir::new("inside");
    let mode = scratch_mode(&dir);
    assert!(refused_path(&RELEASE, &mode.data_dir.join("books.db"), &mode).is_none());
    assert!(refused_path(&RELEASE, &std::env::temp_dir().join("x"), &mode).is_none());
    assert!(refused_path(&RELEASE, Path::new("/srv/elsewhere"), &mode).unwrap().contains("stays inside"));
    let live = run(&RELEASE, &[]).unwrap();
    assert!(refused_path(&RELEASE, Path::new("/srv/elsewhere"), &live).is_none());
}

#[test]
fn a_data_folder_is_judged_on_its_own_without_a_mode() {
    // Anywhere is a candidate: no stay-inside rule, since there is no data folder yet.
    for dir in ["/srv/elsewhere", "/tmp/example-scratch"] {
        assert!(refused_data_dir(&RELEASE, Path::new(dir), true, false).is_none(), "{dir}");
        assert!(refused_data_dir(&RELEASE, Path::new(dir), true, true).is_none(), "{dir}");
    }
    // Scratch refuses the places installed apps keep data, wherever HOME points.
    for dir in [
        "/Users/someone/Library/Application Support/anything",
        "/Users/other/Library/Caches/anything",
        "/home/someone/.config/jamarq/x",
        "/home/someone/.local/share/x",
        "/C/Users/someone/AppData/Roaming/x",
    ] {
        let why = refused_data_dir(&RELEASE, Path::new(dir), true, false).unwrap();
        assert!(why.contains("EXAMPLE_SCRATCH=1 refuses"), "{dir}: {why}");
        assert!(refused_data_dir(&RELEASE, Path::new(dir), false, false).is_none(), "{dir}");
    }
    // A dev build, scratch or not, never takes the release app's folders.
    for dir in [platform("com.example.app"), PathBuf::from("/srv/example-legacy/inner")] {
        let why = refused_data_dir(&RELEASE, &dir, false, true).unwrap();
        assert!(why.contains("The dev build refuses"), "{}: {why}", dir.display());
        assert!(refused_data_dir(&RELEASE, &dir, true, true).unwrap().contains("EXAMPLE_SCRATCH=1 refuses"));
        assert!(refused_data_dir(&RELEASE, &dir, false, false).is_none());
    }
    assert!(refused_data_dir(&RELEASE, &platform("com.example.app.dev"), false, true).is_none());
}

#[test]
fn resolve_and_refused_data_dir_agree_on_a_named_data_folder() {
    for dir in ["/srv/elsewhere", "/Users/someone/Library/Caches/x", "/srv/com.example.app", "/home/a/.cache/x"] {
        for (id, scratch) in [(&RELEASE, false), (&RELEASE, true), (&DEV, false), (&DEV, true)] {
            let flag = if scratch { "1" } else { "0" };
            let resolved = run(id, &[("EXAMPLE_SCRATCH", flag), ("EXAMPLE_DATA_DIR", dir)]);
            // The cache folder, `cache/` inside, is judged too: under the
            // same parts, it is refused exactly when the folder is.
            let judged = refused_data_dir(id, Path::new(dir), scratch, id.is_dev_build());
            assert_eq!(resolved.err(), judged, "{dir}, dev {}, scratch {scratch}", id.is_dev_build());
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_then_dot_dot_is_judged_where_the_kernel_goes() {
    let dir = TestDir::new("dotdot");
    let scratch = dir.0.join("scratch");
    let real = dir.0.join("real/Library/Application Support/com.example.app/inner");
    std::fs::create_dir_all(&scratch).unwrap();
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, scratch.join("link")).unwrap();
    // Lexically scratch/link/.. is scratch; the kernel goes to the real folder's parent.
    let sneaky = scratch.join("link/../data");
    assert!(!is_inside(&sneaky, &scratch));
    assert!(is_release_path(&RELEASE, &sneaky));
    let named = scratch.to_string_lossy().into_owned();
    let mode = run(&RELEASE, &[("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &named)]).unwrap();
    assert!(refused_path(&RELEASE, &sneaky, &mode).is_some());
    assert!(is_inside(&scratch.join("plain/../data"), &scratch));
}

#[test]
fn offline_reaches_only_this_machine() {
    let dir = TestDir::new("offline");
    let offline = scratch_mode(&dir);
    for url in ["http://127.0.0.1:5173/api", "http://localhost:9/", "http://[::1]:9/", "file:///tmp/x", "/tmp/x"] {
        assert!(refused_url(url, &offline).is_none(), "{url}");
    }
    for url in ["https://api.github.com/graphql", "https://140.82.112.6/", "https://127.0.0.1.evil.example/", "http://"]
    {
        assert!(refused_url(url, &offline).is_some_and(|why| why.contains("EXAMPLE_NETWORK=offline")), "{url}");
    }
    let live = run(&RELEASE, &[]).unwrap();
    assert!(refused_url("https://api.github.com/", &live).is_none());
}

#[test]
fn hosts_are_read_without_a_url_crate() {
    assert_eq!(url_host("https://user:pw@Example.COM:8443/p?q#f").as_deref(), Some("example.com"));
    assert_eq!(url_host("http://[::1]:9/").as_deref(), Some("[::1]"));
    assert_eq!(url_host("libsql://db.turso.io").as_deref(), Some("db.turso.io"));
    assert_eq!(url_host("no scheme"), None);
    assert!(is_loopback_host("LOCALHOST") && is_loopback_host("[::1]") && is_loopback_host("127.0.0.2"));
    assert!(!is_loopback_host("10.0.0.1") && !is_loopback_host("localhost.example"));
}

#[test]
fn database_urls_follow_the_mode() {
    let dir = TestDir::new("db");
    let scratch = scratch_mode(&dir);
    let inside = dir.text("data/app.db");
    let file_inside = format!("file:{inside}?mode=rwc");
    for url in [":memory:", "file::memory:?cache=shared", inside.as_str(), file_inside.as_str()] {
        assert!(refused_database_url(&RELEASE, url, &scratch).is_none(), "{url}");
    }
    for url in ["/srv/app.db", "file:///srv/app.db", "libsql://db.turso.io", "http://127.0.0.1:8080"] {
        assert!(refused_database_url(&RELEASE, url, &scratch).is_some(), "{url}");
    }
    let secret = "libsql://db.turso.io?authToken=sekrit";
    assert!(!refused_database_url(&RELEASE, secret, &scratch).unwrap().contains("sekrit"));

    let offline = run(&RELEASE, &[("EXAMPLE_NETWORK", "offline")]).unwrap();
    assert!(refused_database_url(&RELEASE, "/srv/app.db", &offline).is_none());
    assert!(refused_database_url(&RELEASE, "http://127.0.0.1:8080", &offline).is_none());
    assert!(refused_database_url(&RELEASE, "libsql://db.turso.io", &offline).unwrap().contains("offline"));

    let live = run(&RELEASE, &[]).unwrap();
    assert!(refused_database_url(&RELEASE, "libsql://db.turso.io", &live).is_none());
    let dev = run(&DEV, &[]).unwrap();
    let release_db = platform("com.example.app").join("app.db").to_string_lossy().into_owned();
    assert!(refused_database_url(&DEV, &release_db, &dev).is_some());
}

#[test]
fn resolve_refuses_a_database_the_mode_does_not_allow() {
    let dir = TestDir::new("resolve-db");
    let data = dir.text("data");
    let pairs = [("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &data), ("EXAMPLE_DATABASE_URL", "libsql://x.io")];
    assert!(run(&RELEASE, &pairs).unwrap_err().contains("EXAMPLE_DATABASE_URL"));
    let mode = run(&RELEASE, &[("EXAMPLE_DATABASE_URL", "libsql://x.io")]).unwrap();
    assert_eq!(mode.database_url.as_deref(), Some("libsql://x.io"));
}

#[test]
fn keychain_services_move_to_the_dev_id_in_a_dev_build() {
    assert_eq!(keychain_service(&RELEASE, "com.example.app.token"), "com.example.app.token");
    assert_eq!(keychain_service(&DEV, "com.example.app.token"), "com.example.app.dev.token");
    assert_eq!(keychain_service(&DEV, "com.example.app"), "com.example.app.dev");
    assert_eq!(keychain_service(&DEV, "com.example.application"), "com.example.application");
    assert_eq!(keychain_service(&DEV, "other.service"), "other.service");
}

#[test]
fn a_scratch_run_reads_under_its_own_home() {
    let dir = TestDir::new("home");
    let mode = scratch_mode(&dir);
    assert_eq!(scratch_home(&mode), Some(mode.data_dir.join("home")));
    assert_eq!(scratch_home(&run(&RELEASE, &[]).unwrap()), None);
}

#[test]
fn init_records_one_mode_and_everything_is_strict_before_it() {
    static ID: Identity = Identity {
        name: "Kit test",
        prefix: "JAMARQ_KIT_SCRATCH_GUARD_TEST",
        release_id: "com.example.kit-test",
        app_id: "com.example.kit-test",
        legacy_folders: &[],
    };
    // Only this test calls init, so nothing has recorded a mode yet.
    assert!(mode().is_none() && identity().is_none());
    assert!(scratch() && memory_secrets() && offline() && !live_effects());
    assert!(check_path(Path::new("/srv/elsewhere")).is_err());
    assert!(check_path(&std::env::temp_dir().join("x")).is_ok());
    assert!(home().starts_with(std::env::temp_dir()));

    let unused = std::env::temp_dir().join("scratch-guard-unused-platform");
    let p = Platform { data_dir: &unused, cache_dir: None };
    let recorded = init(&ID, &p, true).unwrap();
    assert!(recorded.scratch && scratch() && memory_secrets() && offline());
    assert_eq!(identity(), Some(&ID));
    assert!(std::ptr::eq(init(&ID, &p, true).unwrap(), recorded), "a second init returns the same mode");
    assert!(check_path(&recorded.data_dir.join("x")).is_ok());
    assert!(check_path(Path::new("/Users/someone/Library/Application Support/x")).is_err());
    assert_eq!(home(), recorded.data_dir.join("home"));
    assert!(!unused.exists(), "a test build never makes the platform folder");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bits = std::fs::metadata(&recorded.data_dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(bits, 0o700);
    }
    let _ = std::fs::remove_dir_all(&recorded.data_dir);
}

#[test]
fn private_dir_makes_new_and_existing_folders_private() {
    let dir = TestDir::new("private");
    let fresh = dir.0.join("a/b");
    private_dir(&fresh).unwrap();
    assert!(fresh.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let old = dir.0.join("old");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_dir(&old).unwrap();
        for folder in [&fresh, &old] {
            assert_eq!(std::fs::metadata(folder).unwrap().permissions().mode() & 0o777, 0o700);
        }
    }
}

#[test]
fn cargo_test_binaries_are_tests_wherever_they_are_built() {
    for exe in [
        "/work/app/target/debug/deps/app-1a2b3c",
        "/work/app/target/release/deps/bench-9f",
        "/work/app/target/aarch64-apple-darwin/debug/deps/focus_tests-77",
        "C:/work/app/target/debug/deps/app-1a2b3c.exe",
    ] {
        assert!(is_cargo_test_executable(Path::new(exe)), "{exe}");
    }
    for exe in [
        "/work/app/target/debug/app",
        "/Applications/Example.app/Contents/MacOS/example",
        "/work/deps/app",
        "/work/app/target/deps/app",
        "/work/app/out/debug/deps/app",
        "app",
    ] {
        assert!(!is_cargo_test_executable(Path::new(exe)), "{exe}");
    }
    // This test binary is one cargo built, so the real check agrees.
    assert!(test_run());
}

#[test]
fn backslashes_and_odd_urls_never_pass_as_loopback() {
    let dir = TestDir::new("bypass");
    let offline = scratch_mode(&dir);
    for url in [
        "http://evil.com\\@127.0.0.1/",
        "http:\\\\evil.com",
        "http:\\\\evil.com\\x",
        "https:/evil.com/",
        "https:evil.com",
        "http://127.0.0.1:80@evil.com/",
        "http://127.0.0.1:8o/",
        "http://[::1/",
        "http://[::1]x/",
        "mailto:someone@evil.com",
        "ws://evil.com",
        "\\\\evil\\share\\x",
        "//evil/share/x",
        "file://evil/share/x",
        "file:\\\\evil\\share\\x",
        "file:////evil/share/x",
    ] {
        assert!(refused_url(url, &offline).is_some_and(|why| why.contains("EXAMPLE_NETWORK=offline")), "{url}");
    }
    // A URL parser drops tabs, so this one reaches 127.0.0.1, as judged.
    for url in [
        "http://evil.com@127.0.0.1/",
        "http://evil.com\t@127.0.0.1/",
        "http:\\\\127.0.0.1:9\\x",
        "file://localhost/tmp/x",
        "file:/tmp/x",
    ] {
        assert!(refused_url(url, &offline).is_none(), "{url}");
    }
    assert_eq!(url_host("http://evil.com\\@127.0.0.1/").as_deref(), Some("evil.com"));
    assert_eq!(url_host("http:\\\\Evil.com\\x").as_deref(), Some("evil.com"));
    assert_eq!(url_host("http://a:b:c/"), None);
}

#[test]
fn shares_are_another_machine_for_a_database() {
    let dir = TestDir::new("db-share");
    let scratch = scratch_mode(&dir);
    let offline = run(&RELEASE, &[("EXAMPLE_NETWORK", "offline")]).unwrap();
    let live = run(&RELEASE, &[]).unwrap();
    for url in [
        "\\\\evil\\share\\app.db",
        "//evil/share/app.db",
        "file://evil/share/app.db",
        "file:\\\\evil\\share\\app.db",
        "file:////evil/share/app.db",
        "libsql:\\\\evil.example",
        "http://evil.com\\@127.0.0.1/",
    ] {
        assert!(refused_database_url(&RELEASE, url, &scratch).is_some(), "scratch {url}");
        assert!(refused_database_url(&RELEASE, url, &offline).is_some(), "offline {url}");
        assert!(refused_database_url(&RELEASE, url, &live).is_none(), "live {url}");
    }
    assert!(refused_database_url(&RELEASE, "file://localhost/srv/app.db", &offline).is_none());
}

#[test]
fn only_one_mode_is_recorded_however_init_calls_race() {
    static ID: Identity = Identity {
        name: "Race test",
        prefix: "JAMARQ_KIT_RACE_TEST",
        release_id: "com.example.race",
        app_id: "com.example.race",
        legacy_folders: &[],
    };
    static RACE: State = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    let dir = TestDir::new("race");
    let modes: Vec<Mode> = ["a", "b"]
        .iter()
        .map(|name| {
            let data = dir.text(name);
            let id = Identity { name: "Race test", prefix: "EXAMPLE", ..RELEASE };
            let mut mode = run(&id, &[("EXAMPLE_SCRATCH", "1"), ("EXAMPLE_DATA_DIR", &data)]).unwrap();
            mode.prefix = ID.prefix.to_string();
            mode
        })
        .collect();
    let prepared = AtomicUsize::new(0);
    let barrier = std::sync::Barrier::new(2);
    let results: Vec<Result<&'static Mode, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = modes
            .iter()
            .map(|mode| {
                let (barrier, prepared) = (&barrier, &prepared);
                scope.spawn(move || {
                    barrier.wait();
                    record(&RACE, &LOCK, &ID, mode.clone(), |_| {
                        prepared.fetch_add(1, Ordering::SeqCst);
                        Ok(())
                    })
                })
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });
    let won: Vec<&Mode> = results.iter().filter_map(|result| result.as_ref().ok().copied()).collect();
    assert_eq!(won.len(), 1, "exactly one mode is recorded: {results:?}");
    assert!(results.iter().any(|result| result.as_ref().is_err_and(|why| why.contains("differently"))));
    assert_eq!(prepared.load(Ordering::SeqCst), 1, "only the recorded mode is prepared");
    assert!(std::ptr::eq(RACE.get().map(|(_, mode)| mode).unwrap(), won[0]));
    // The same mode again is the recorded one.
    let again = record(&RACE, &LOCK, &ID, won[0].clone(), |_| Ok(())).unwrap();
    assert!(std::ptr::eq(again, won[0]));
}
