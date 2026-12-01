//! Which build this is, where its data lives, and what a scratch run refuses
//! (`docs/desktop-app-standard.md`, section 5, in agentic-instructions).
//!
//! Copied byte-identical into each app that adopts it. Do not edit a copy:
//! change the reference in the jamarq-app-kit repository
//! (`rust/src/scratch_guard`), then copy the folder and its record,
//! `scratch-guard.sha256`, into each app. The app passes only its identity
//! ([`Identity`]), the platform's folders ([`Platform`]) and whether this is
//! a test build.
//!
//! The variables, read once at launch, all named with the app's prefix:
//!
//! - `<PREFIX>_DATA_DIR`: the data folder. Every build honours it, the
//!   release build included. Unset, a release or dev build uses the
//!   platform's folder for its own app id, and a scratch run refuses to start.
//!   When it is set, the cache goes in `cache/` inside it.
//! - `<PREFIX>_DATABASE_URL`: where the database lives, when it is not a file
//!   the app finds in its data folder. In a scratch run only `:memory:` or a
//!   file inside the data folder is allowed; offline, only a file or a
//!   loopback server.
//! - `<PREFIX>_SECRETS`: `keychain` (the default) or `memory`.
//! - `<PREFIX>_NETWORK`: `live` (the default) or `offline`. Offline, the app
//!   reaches nothing but this machine.
//! - `<PREFIX>_SCRATCH`: `1` makes the data folder mandatory, defaults the
//!   secrets to `memory` and the network to `offline`, refuses `keychain` and
//!   `live`, and keeps every path inside the data folder or the temp folder,
//!   away from the release app's folders, the platform folders where
//!   installed apps keep data (`Library/Application Support` and
//!   `Library/Caches` on a Mac, `%APPDATA%` and `%LOCALAPPDATA%` on Windows,
//!   `~/.local/share` and `~/.cache` on Linux) and `.config/jamarq`.
//!
//! Two app ids: the release id, and `<release id>.dev` for debug and worktree
//! builds. A dev build never opens the release app's folders and names its
//! Keychain items after its own id ([`keychain_service`]). A test build is
//! always a scratch run, whatever the environment says.
//!
//! What counts as a test build. The app passes `test_build`, but `cfg!(test)`
//! in the app is false in `tests/*.rs`, doc-tests and benches, so [`init`]
//! also treats the process as a test when this module is compiled for the
//! app's own unit tests, or when the running executable sits in a cargo
//! `target/<profile>/deps/` folder, where cargo puts every test and bench
//! binary it builds ([`is_cargo_test_executable`]). A doc-test runs from
//! elsewhere: one that calls [`init`] passes `test_build: true` itself.
//!
//! Until [`init`] has run, and when it refused to start, every check answers
//! as strictly as it can: scratch, memory secrets, offline, and no path
//! outside the temp folder.

#![allow(dead_code)]

use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// The kit version this copy last changed in.
pub const MODULE_VERSION: u32 = 2;

/// Who the app is. Apps declare one as a `const` and pass it in; nothing in
/// this folder names an app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The app's name as people see it, for messages (`Atlas`).
    pub name: &'static str,
    /// The variable prefix, without the underscore (`ATLAS`).
    pub prefix: &'static str,
    /// The release bundle id (`com.jamarq.atlas`). Never changes.
    pub release_id: &'static str,
    /// This build's id: the release id or `<release id>.dev`, usually baked
    /// in by build.rs.
    pub app_id: &'static str,
    /// Other folder names that hold the release app's data (Atlas's
    /// `jamarq-atlas`). Matched as whole path parts, so they must be
    /// distinctive.
    pub legacy_folders: &'static [&'static str],
}

impl Identity {
    /// The dev build's id, `<release id>.dev`.
    pub fn dev_id(&self) -> String {
        format!("{}.dev", self.release_id)
    }

    /// Whether this is a dev build (any id but the release id).
    pub fn is_dev_build(&self) -> bool {
        self.app_id != self.release_id
    }

    /// The full name of one of this app's variables: `var("DATA_DIR")` is
    /// `ATLAS_DATA_DIR`.
    pub fn var(&self, suffix: &str) -> String {
        format!("{}_{suffix}", self.prefix)
    }
}

/// Where secrets are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Secrets {
    Keychain,
    Memory,
}

/// Whether the app may reach other machines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Live,
    Offline,
}

/// The platform's folders for this build's app id (Tauri's `app_data_dir`
/// and `app_cache_dir`, for example), used when `<PREFIX>_DATA_DIR` is unset.
#[derive(Clone, Copy, Debug)]
pub struct Platform<'a> {
    pub data_dir: &'a Path,
    pub cache_dir: Option<&'a Path>,
}

/// How this run treats data, secrets and the network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mode {
    /// The variable prefix, so messages name the right variables.
    pub prefix: String,
    pub dev: bool,
    pub scratch: bool,
    pub secrets: Secrets,
    pub network: Network,
    /// `<PREFIX>_NETWORK=live` was set by name rather than taken as the
    /// default. It never lets a dev build make live effects
    /// ([`live_effects_allowed`]); an app may read it for its own checks.
    pub live_by_name: bool,
    pub data_dir: PathBuf,
    pub cache_dir: Option<PathBuf>,
    pub database_url: Option<String>,
}

impl Mode {
    fn var(&self, suffix: &str) -> String {
        format!("{}_{suffix}", self.prefix)
    }
}

fn choice(get: &dyn Fn(&str) -> Option<String>, key: &str, allowed: &[&str]) -> Result<Option<String>, String> {
    match get(key).map(|value| value.trim().to_string()).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) if allowed.contains(&value.as_str()) => Ok(Some(value)),
        Some(value) => Err(format!("{key} must be one of {}, not {value}.", allowed.join(", "))),
    }
}

/// This run's mode from its variables (`get`), the platform's folders and
/// whether this is a test build. An error is a refusal to start.
///
/// `test_build` is taken as given here; [`init`] adds what it can detect
/// ([`test_run`]). An app calling `resolve` itself passes
/// `cfg!(test) || scratch_guard::test_run()` or stricter.
pub fn resolve(
    id: &Identity,
    get: &dyn Fn(&str) -> Option<String>,
    p: &Platform,
    test_build: bool,
) -> Result<Mode, String> {
    let dev_id = id.dev_id();
    if id.app_id != id.release_id && id.app_id != dev_id {
        return Err(format!(
            "{}'s app id is {}, which is neither its release id {} nor {dev_id}.",
            id.name, id.app_id, id.release_id
        ));
    }
    let dev = id.is_dev_build();
    let (scratch_var, data_var, db_var) = (id.var("SCRATCH"), id.var("DATA_DIR"), id.var("DATABASE_URL"));
    let (secrets_var, network_var) = (id.var("SECRETS"), id.var("NETWORK"));
    let scratch = test_build || choice(get, &scratch_var, &["0", "1"])?.as_deref() == Some("1");

    let secrets = match choice(get, &secrets_var, &["keychain", "memory"])?.as_deref() {
        Some("keychain") if scratch => {
            return Err(format!("{scratch_var}=1 refuses the Keychain: set {secrets_var}=memory or leave it unset."));
        }
        Some("keychain") => Secrets::Keychain,
        Some(_) => Secrets::Memory,
        None if scratch => Secrets::Memory,
        None => Secrets::Keychain,
    };
    let named_network = choice(get, &network_var, &["live", "offline"])?;
    let network = match named_network.as_deref() {
        Some("live") if scratch => {
            return Err(format!("{scratch_var}=1 refuses the network: set {network_var}=offline or leave it unset."));
        }
        Some("live") => Network::Live,
        Some(_) => Network::Offline,
        None if scratch => Network::Offline,
        None => Network::Live,
    };

    let named = |key: &str| get(key).map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
    let (data_dir, cache_dir) = match named(&data_var) {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            let cache = dir.join("cache");
            (dir, Some(cache))
        }
        None if test_build => {
            let dir = std::env::temp_dir().join(format!("{dev_id}-test-{}", std::process::id()));
            let cache = dir.join("cache");
            (dir, Some(cache))
        }
        None if scratch => return Err(format!("{scratch_var}=1 needs {data_var}, a scratch folder of its own.")),
        None => (p.data_dir.to_path_buf(), p.cache_dir.map(Path::to_path_buf)),
    };
    for folder in std::iter::once(&data_dir).chain(cache_dir.as_ref()) {
        if let Some(why) = refused_data_dir(id, folder, scratch, dev) {
            return Err(why);
        }
    }

    let mode = Mode {
        prefix: id.prefix.to_string(),
        dev,
        scratch,
        secrets,
        network,
        live_by_name: named_network.as_deref() == Some("live"),
        data_dir,
        cache_dir,
        database_url: named(&db_var),
    };
    if let Some(why) = mode.database_url.as_deref().and_then(|url| refused_database_url(id, url, &mode)) {
        return Err(why);
    }
    Ok(mode)
}

type State = OnceLock<(&'static Identity, Mode)>;

static STATE: State = OnceLock::new();
static RECORDING: Mutex<()> = Mutex::new(());

/// Whether `exe` is a binary cargo built for a test or bench run: its folder
/// is `deps` inside `target/<profile>/` (or `target/<target triple>/<profile>/`).
pub fn is_cargo_test_executable(exe: &Path) -> bool {
    let named = |path: Option<&Path>, name: &str| path.and_then(Path::file_name).is_some_and(|part| part == name);
    let deps = exe.parent();
    if !named(deps, "deps") {
        return false;
    }
    let profile = deps.and_then(Path::parent);
    let above = profile.and_then(Path::parent);
    named(above, "target") || named(above.and_then(Path::parent), "target")
}

/// Whether this process is a test, as far as it can tell: this module was
/// compiled for the app's unit tests, or the running executable is one cargo
/// built for a test or bench run.
pub fn test_run() -> bool {
    cfg!(test) || std::env::current_exe().is_ok_and(|exe| is_cargo_test_executable(&exe))
}

/// Works out this run's mode from the process's variables, makes the data
/// folder private (0700) and records the mode, once, before anything reads or
/// writes data. A second call returns the recorded mode when it agrees, and
/// an error when it does not, however the calls interleave.
///
/// `test_build` is the app's `cfg!(test)` or its own test flag; the run is a
/// test build, and so scratch, when that is true or [`test_run`] is.
pub fn init(id: &'static Identity, p: &Platform, test_build: bool) -> Result<&'static Mode, String> {
    let mode = resolve(id, &|key| std::env::var(key).ok(), p, test_build || test_run())?;
    record(&STATE, &RECORDING, id, mode, |mode| {
        private_dir(&mode.data_dir).map_err(|error| {
            format!("{} could not make its data folder {} private: {error}", id.name, mode.data_dir.display())
        })
    })
}

/// Records `mode` in `state` unless one is there already. `prepare` runs only
/// for the mode that is recorded, before it is. One call at a time, so a
/// second mode is never dropped in favour of the first in silence.
fn record(
    state: &'static State,
    lock: &Mutex<()>,
    id: &'static Identity,
    mode: Mode,
    prepare: impl FnOnce(&Mode) -> Result<(), String>,
) -> Result<&'static Mode, String> {
    let _held = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((recorded_id, recorded)) = state.get() {
        return if *recorded_id == id && *recorded == mode {
            Ok(recorded)
        } else {
            Err(format!("{}'s data mode was already set for this run, differently.", id.name))
        };
    }
    prepare(&mode)?;
    match state.set((id, mode)) {
        Ok(()) => state.get().map(|(_, recorded)| recorded).ok_or_else(|| "the data mode was not recorded".to_string()),
        Err(_) => Err(format!("{}'s data mode was already set for this run, differently.", id.name)),
    }
}

/// This run's mode, once [`init`] has recorded one.
pub fn mode() -> Option<&'static Mode> {
    STATE.get().map(|(_, mode)| mode)
}

/// The identity [`init`] was given.
pub fn identity() -> Option<&'static Identity> {
    STATE.get().map(|(id, _)| *id)
}

/// Whether this is a scratch run. True until [`init`] has succeeded.
pub fn scratch() -> bool {
    mode().is_none_or(|mode| mode.scratch)
}

/// Whether secrets stay in memory. True until [`init`] has succeeded.
pub fn memory_secrets() -> bool {
    mode().is_none_or(|mode| mode.secrets == Secrets::Memory)
}

/// Whether this run is offline. True until [`init`] has succeeded.
pub fn offline() -> bool {
    mode().is_none_or(|mode| mode.network == Network::Offline)
}

/// Whether a run may make changes other people can see (send, post,
/// publish): a release build, online and not scratch. A dev build never
/// does, whatever `<PREFIX>_NETWORK` says (desktop app standard, section 5).
pub fn live_effects_allowed(m: &Mode) -> bool {
    m.network == Network::Live && !m.scratch && !m.dev
}

/// [`live_effects_allowed`] for this process. False until [`init`] has succeeded.
pub fn live_effects() -> bool {
    mode().is_some_and(live_effects_allowed)
}

// Paths

/// An absolute path with `.` and `..` worked out, through the symlinks of
/// whatever part of it exists already.
fn resolved(path: &Path) -> PathBuf {
    let absolute =
        if path.is_absolute() { path.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(path) };
    let mut out = PathBuf::new();
    for part in absolute.components() {
        match part {
            // The kernel follows a link before it goes up, so `<link>/..` is
            // the link's target's parent, never its lexical one.
            Component::ParentDir => {
                if let Ok(real) = out.canonicalize() {
                    out = real;
                }
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    let mut existing = out.clone();
    let mut rest = Vec::new();
    while !existing.exists() {
        match existing.file_name() {
            Some(name) => rest.push(name.to_os_string()),
            None => break,
        }
        if !existing.pop() {
            break;
        }
    }
    let mut real = existing.canonicalize().unwrap_or(existing);
    for name in rest.into_iter().rev() {
        real.push(name);
    }
    real
}

/// Whether the path's parts hold `run` in order, compared without case.
fn has_run(path: &Path, run: &[&str]) -> bool {
    let parts: Vec<String> = path
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    parts.windows(run.len()).any(|window| window.iter().zip(run).all(|(have, want)| *have == want.to_ascii_lowercase()))
}

/// Whether `path` is `dir` or inside it, both resolved.
pub fn is_inside(path: &Path, dir: &Path) -> bool {
    within(&resolved(path), &resolved(dir))
}

/// Whether `path` is one of the release app's folders or inside one, wherever
/// HOME points: any part named the release id or a legacy folder.
pub fn is_release_path(id: &Identity, path: &Path) -> bool {
    let path = resolved(path);
    std::iter::once(id.release_id).chain(id.legacy_folders.iter().copied()).any(|name| has_run(&path, &[name]))
}

fn refusal(id: &Identity, path: &Path, scratch: bool, dev: bool, inside: Option<&Path>) -> Option<String> {
    let scratch_var = id.var("SCRATCH");
    let data_var = id.var("DATA_DIR");
    let path = resolved(path);
    let shown = path.display();
    if (scratch || dev) && is_release_path(id, &path) {
        let who = if scratch { format!("{scratch_var}=1") } else { "The dev build".to_string() };
        return Some(format!(
            "{who} refuses {shown}: it is the installed {}'s data. Point {data_var} somewhere else.",
            id.name
        ));
    }
    if !scratch {
        return None;
    }
    // Windows' temp folder is %LOCALAPPDATA%\Temp, so the temp folder is
    // judged before the platform folders.
    let in_temp = within(&path, &resolved(&std::env::temp_dir()));
    let platform = PLATFORM_FOLDERS.iter().find(|(run, _)| !in_temp && has_run(&path, run));
    if let Some((_, place)) = platform {
        return Some(format!(
            "{scratch_var}=1 refuses {shown}: it is under {place}, where installed apps keep their data."
        ));
    }
    if has_run(&path, &[".config", "jamarq"]) {
        return Some(format!(
            "{scratch_var}=1 refuses {shown}: it is under ~/.config/jamarq, where the real apps keep their settings."
        ));
    }
    match inside {
        Some(inside) if !in_temp && !within(&path, &resolved(inside)) => Some(format!(
            "{scratch_var}=1 refuses {shown}: a scratch run stays inside {data_var} ({}) or the temp folder.",
            inside.display()
        )),
        _ => None,
    }
}

/// The platform folders where installed apps keep their data, refused in a
/// scratch run on every platform (a Mac path can turn up in a Windows test).
const PLATFORM_FOLDERS: [(&[&str], &str); 6] = [
    (&["Library", "Application Support"], "~/Library/Application Support"),
    (&["Library", "Caches"], "~/Library/Caches"),
    (&["AppData", "Roaming"], "%APPDATA%"),
    (&["AppData", "Local"], "%LOCALAPPDATA%"),
    (&[".local", "share"], "~/.local/share"),
    (&[".cache"], "~/.cache"),
];

/// Whether resolved `path` is resolved `dir` or inside it; without case on
/// Windows, whose file names ignore it.
fn within(path: &Path, dir: &Path) -> bool {
    if cfg!(windows) {
        let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
        lower(path).starts_with(lower(dir))
    } else {
        path.starts_with(dir)
    }
}

/// Why this run may not touch `path`, if it may not. Matched on the path's
/// parts, so a scratch HOME cannot hide the real folders, and through
/// symlinks the way the kernel follows them.
pub fn refused_path(id: &Identity, path: &Path, m: &Mode) -> Option<String> {
    refusal(id, path, m.scratch, m.dev, m.scratch.then_some(m.data_dir.as_path()))
}

/// Why `dir` may not be the data folder of a run that is `scratch` or `dev`,
/// if it may not: the rule [`resolve`] applies to `<PREFIX>_DATA_DIR`, judged
/// before there is a [`Mode`]. It is the candidate folder itself, so the
/// stay-inside-the-data-folder rule does not apply; every other refusal of
/// [`refused_path`] does.
pub fn refused_data_dir(id: &Identity, dir: &Path, scratch: bool, dev: bool) -> Option<String> {
    refusal(id, dir, scratch, dev, None)
}

/// Refuses a path this process may not touch. Before [`init`] has succeeded,
/// only the temp folder is allowed.
pub fn check_path(path: &Path) -> Result<(), String> {
    match STATE.get() {
        Some((id, mode)) => refused_path(id, path, mode).map_or(Ok(()), Err),
        None if is_inside(path, &std::env::temp_dir()) => Ok(()),
        None => Err(format!(
            "{} is refused: this run's data mode is not set, so nothing outside the temp folder is allowed.",
            path.display()
        )),
    }
}

/// The HOME a scratch run reads under, `<data folder>/home`, so code that
/// finds folders from HOME never reaches the owner's real ones. None outside
/// scratch.
pub fn scratch_home(m: &Mode) -> Option<PathBuf> {
    m.scratch.then(|| m.data_dir.join("home"))
}

/// The HOME this process reads under: the scratch home in a scratch run, the
/// process's HOME otherwise, and a folder in the temp folder until [`init`]
/// has succeeded.
pub fn home() -> PathBuf {
    match mode() {
        None => std::env::temp_dir().join("scratch-guard-unset-home"),
        Some(mode) => scratch_home(mode).unwrap_or_else(|| {
            std::env::var_os("HOME").filter(|home| !home.is_empty()).map_or_else(|| PathBuf::from("/"), PathBuf::from)
        }),
    }
}

/// Makes a folder private, new or already there: 0700 on Unix. On Windows it
/// only creates the folder; std cannot set an ACL, and a folder under the
/// user's profile (`%LOCALAPPDATA%`, `%APPDATA%`) already allows only that
/// user, SYSTEM and administrators.
pub fn private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(dir)
}

// The network

/// Whether `host` (a name or an address, brackets allowed) is this machine.
pub fn is_loopback_host(host: &str) -> bool {
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    host.eq_ignore_ascii_case("localhost") || host.parse::<IpAddr>().is_ok_and(|address| address.is_loopback())
}

/// The text as a URL parser reads it: trimmed, without the tabs and newlines
/// it drops, and with `\` as `/`, which it is in an http(s) URL.
fn url_text(text: &str) -> String {
    text.trim().chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).map(|c| if c == '\\' { '/' } else { c }).collect()
}

/// The scheme `text` starts with, if it starts with one (see [`has_scheme`]).
fn scheme_of(text: &str) -> Option<&str> {
    has_scheme(text).then(|| text.split_once(':').map(|(scheme, _)| scheme)).flatten()
}

/// The host a URL names (`scheme://user@host:port/path`), lowercased: the
/// part after the last `@` of the authority, as a URL parser reads it, with
/// `\` as `/`. None when there is no scheme or the authority does not parse
/// cleanly (a port that is not a number, an unclosed `[`, an empty host).
pub fn url_host(url: &str) -> Option<String> {
    let text = url_text(url);
    let scheme = scheme_of(&text)?;
    // Special schemes ignore any number of slashes after the colon; reading
    // every scheme that way only ever finds a host where there may be none.
    let rest = text[scheme.len() + 1..].trim_start_matches('/');
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let digits = |port: &str| port.chars().all(|c| c.is_ascii_digit());
    let host = match authority.strip_prefix('[') {
        Some(inner) => {
            let (inside, after) = inner.split_once(']')?;
            if !(after.is_empty() || after.strip_prefix(':').is_some_and(digits)) {
                return None;
            }
            &authority[..inside.len() + 2]
        }
        None => match authority.split_once(':') {
            Some((host, port)) if digits(port) => host,
            Some(_) => return None,
            None => authority,
        },
    };
    (!host.is_empty() && !host.contains(char::is_whitespace)).then(|| host.to_ascii_lowercase())
}

/// The machine a network path names: `\\host\share` or `//host/share`.
/// Empty when the host is missing; None for any other path.
fn share_host(path: &str) -> Option<String> {
    let text = url_text(path);
    let rest = text.strip_prefix("//")?;
    Some(rest.split('/').next().unwrap_or("").to_ascii_lowercase())
}

/// The machine a `file:` URL's text after `file:` names, when it names one
/// other than this: a host that is not empty or `localhost`, or a path that
/// is itself a network share (`file:////host/share`).
fn file_url_host(rest: &str) -> Option<String> {
    let text = url_text(rest);
    let after = text.strip_prefix("//")?;
    let (host, path) = after.find('/').map_or((after, ""), |at| after.split_at(at));
    if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
        return Some(host.to_ascii_lowercase());
    }
    share_host(path)
}

/// Why this run may not reach `url`, if it may not: offline, only this
/// machine is reachable. Any text that starts with a scheme is a URL and
/// must name a loopback host; a URL that does not parse cleanly is refused. A
/// plain path, or a `file:` URL with no host or `localhost`, is a file here;
/// a network share (`\\host\share`, `//host/share`, `file://host/...`) is not.
pub fn refused_url(url: &str, m: &Mode) -> Option<String> {
    if m.network == Network::Live {
        return None;
    }
    let why = format!("{}=offline (or {}=1)", m.var("NETWORK"), m.var("SCRATCH"));
    let share = |host: String| {
        let host = if host.is_empty() { "a network share".to_string() } else { host };
        Some(format!("{why} refuses {host}: a network share is another machine."))
    };
    if let Some(host) = share_host(url) {
        return share(host);
    }
    let text = url_text(url);
    match scheme_of(&text) {
        None => None,
        Some(scheme) if scheme.eq_ignore_ascii_case("file") => file_url_host(&text[5..]).and_then(share),
        Some(_) => match url_host(&text) {
            Some(host) if is_loopback_host(&host) => None,
            Some(host) => Some(format!("{why} refuses {host}: only this machine is reachable.")),
            None => Some(format!("{why} refuses a URL it cannot read a host from.")),
        },
    }
}

// The database

enum Database {
    Memory,
    File(PathBuf),
    Remote(Option<String>),
    /// A file on another machine's share: `\\host\share\app.db`,
    /// `//host/share/app.db`, `file://host/share/app.db`.
    Share(String),
}

/// Whether `text` starts with a URL scheme (two or more letters, digits,
/// `+`, `-` or `.`, then a colon), so `C:\data.db` stays a path.
fn has_scheme(text: &str) -> bool {
    text.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() >= 2
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

fn database(url: &str) -> Database {
    let text = url.trim();
    if let Some(host) = share_host(text) {
        return Database::Share(host);
    }
    let file = text.get(..5).filter(|head| head.eq_ignore_ascii_case("file:")).map(|_| &text[5..]);
    let path = match file {
        Some(rest) => {
            if let Some(host) = file_url_host(rest) {
                return Database::Share(host);
            }
            match rest.strip_prefix("//") {
                Some(after) => after.find('/').map_or("", |at| &after[at..]),
                None => rest,
            }
        }
        None if has_scheme(text) => return Database::Remote(url_host(text)),
        None => text,
    };
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    match path {
        ":memory:" | "" => Database::Memory,
        _ => Database::File(PathBuf::from(path)),
    }
}

/// Why this run may not use the database at `url`, if it may not. Scratch
/// allows only `:memory:` or a file inside the data folder; offline allows a
/// file or a loopback server; a dev build never opens the release app's file.
pub fn refused_database_url(id: &Identity, url: &str, m: &Mode) -> Option<String> {
    let (db_var, scratch_var, network_var) = (id.var("DATABASE_URL"), id.var("SCRATCH"), id.var("NETWORK"));
    match database(url) {
        Database::Memory => None,
        Database::File(path) => {
            if m.scratch && !is_inside(&path, &m.data_dir) {
                return Some(format!(
                    "{scratch_var}=1 refuses {db_var} {}: a scratch database is :memory: or a file inside {} ({}).",
                    path.display(),
                    id.var("DATA_DIR"),
                    m.data_dir.display()
                ));
            }
            refusal(id, &path, m.scratch, m.dev, None)
        }
        Database::Share(_) | Database::Remote(_) if m.network == Network::Live && !m.scratch => None,
        Database::Share(host) => {
            let host = if host.is_empty() { "a network share".to_string() } else { host };
            let who = if m.scratch { format!("{scratch_var}=1") } else { format!("{network_var}=offline") };
            Some(format!("{who} refuses {db_var} on {host}: a network share is another machine."))
        }
        Database::Remote(Some(host)) if !m.scratch && is_loopback_host(&host) => None,
        // The URL itself is never shown: it can carry a token.
        Database::Remote(host) => {
            let host = host.unwrap_or_else(|| "a server".to_string());
            Some(if m.scratch {
                format!(
                    "{scratch_var}=1 refuses {db_var} on {host}: a scratch database is :memory: or a file inside the data folder."
                )
            } else {
                format!("{network_var}=offline refuses {db_var} on {host}: only a file or a server on this machine.")
            })
        }
    }
}

// Secrets

/// A Keychain service name for this build: in a dev build a name that starts
/// with the release id (`com.example.app.token`) gets the dev id instead
/// (`com.example.app.dev.token`), so the dev build never reads the release
/// app's items. Other names, and every name in a release build, are unchanged.
pub fn keychain_service(id: &Identity, base: &str) -> String {
    if !id.is_dev_build() {
        return base.to_string();
    }
    if base == id.release_id {
        return id.dev_id();
    }
    match base.strip_prefix(id.release_id).and_then(|rest| rest.strip_prefix('.')) {
        Some(rest) => format!("{}.{rest}", id.dev_id()),
        None => base.to_string(),
    }
}

#[cfg(test)]
mod tests;
