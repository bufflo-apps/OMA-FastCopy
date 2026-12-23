//! OMA-FastCopy core: copy / move files and folders with a preview first.
//!
//! Safety rules baked in here (the UI cannot bypass them):
//! - Nothing is written by planning. `plan_copy` only reads metadata.
//! - A conflicting destination defaults to "skip". Overwrite and rename
//!   happen only when the caller passes that resolution explicitly.
//! - Overwriting a file copies to a temp file in the destination folder
//!   first and renames over the old file at the end, so cancelling or
//!   failing mid-copy leaves the original destination file untouched.
//! - Move = copy + verify (size + content hash read back) and only then
//!   are sources listed as delete candidates. Deleting originals is a
//!   separate call the UI makes after its own preview + confirm, and it
//!   re-checks that each destination still exists with the right size
//!   before removing the source.
//! - Copying a folder into itself (destination inside a source folder)
//!   and copying a file onto itself are refused.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, FileTimes};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime};

pub const THEMES: [&str; 10] = [
    "caramel",
    "beige-pink",
    "lavender",
    "clean-white",
    "light-gray",
    "slate",
    "dark-green",
    "navy",
    "dark-gray",
    "black",
];

/// Hard cap so a huge tree cannot blow up memory in the preview list.
pub const MAX_ENTRIES: usize = 500_000;
const CHUNK: usize = 4 * 1024 * 1024;

// ---------------------------------------------------------------- settings

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_language")]
    pub language: String,
    /// "copy" or "move" — last mode the user picked.
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub last_dest: String,
    /// Verify copies by reading them back (move always verifies).
    #[serde(default)]
    pub verify_copy: bool,
}

fn default_theme() -> String {
    "caramel".into()
}
fn default_language() -> String {
    "en".into()
}
fn default_mode() -> String {
    "copy".into()
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: default_theme(),
            language: default_language(),
            mode: default_mode(),
            last_dest: String::new(),
            verify_copy: false,
        }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = default_theme();
        }
        if self.language != "ko" {
            self.language = "en".into();
        }
        if self.mode != "move" {
            self.mode = "copy".into();
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub settings: Settings,
}

pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omafastcopy");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("omafastcopy")
}

pub fn load_store(dir: &Path) -> Store {
    let path = dir.join("state.json");
    let mut store: Store = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    store.settings.normalize();
    store
}

pub fn save_store(dir: &Path, store: &Store) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join("state.json.tmp");
    fs::write(
        &tmp,
        serde_json::to_string_pretty(store).unwrap_or_default(),
    )?;
    fs::rename(&tmp, dir.join("state.json"))
}

// ------------------------------------------------------------------- plan

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    File,
    Dir,
    Symlink,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEntry {
    pub index: usize,
    pub src: String,
    pub dest: String,
    pub kind: EntryKind,
    pub size: u64,
    /// None, or one of: exists / type_mismatch / same_file / duplicate.
    pub conflict: Option<String>,
    pub conflict_detail: String,
    /// True when a destination folder already exists and will be merged.
    pub merge: bool,
    #[serde(default)]
    pub link_target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub sources: Vec<String>,
    pub dest_dir: String,
    pub mode: String,
    /// Destination folder does not exist yet and will be created.
    pub dest_will_create: bool,
    pub entries: Vec<PlanEntry>,
    pub total_files: usize,
    pub total_bytes: u64,
    pub conflict_count: usize,
    pub errors: Vec<String>,
}

fn absolutize(p: &Path) -> PathBuf {
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(p)
    };
    // Lexical normalization (no symlink resolution) so ".." cannot hide
    // a destination-inside-source.
    let mut out = PathBuf::new();
    for c in joined.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Canonical form when the path exists, else canonical nearest ancestor
/// plus the remaining tail. Used for inside-itself checks.
fn canonical_like(p: &Path) -> PathBuf {
    let abs = absolutize(p);
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut cur: &Path = &abs;
    loop {
        if let Ok(canon) = fs::canonicalize(cur) {
            let mut out = canon;
            for part in tail.iter().rev() {
                out.push(part);
            }
            return out;
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(name)) => {
                tail.push(name.to_os_string());
                cur = parent;
            }
            _ => return abs,
        }
    }
}

fn is_inside(child: &Path, parent: &Path) -> bool {
    child != parent && child.starts_with(parent)
}

struct Planner {
    entries: Vec<PlanEntry>,
    errors: Vec<String>,
    seen_dest: HashSet<PathBuf>,
    total_bytes: u64,
    total_files: usize,
}

impl Planner {
    fn push(&mut self, src: &Path, dest: &Path, kind: EntryKind, size: u64, link_target: String) {
        if self.entries.len() >= MAX_ENTRIES {
            return;
        }
        let mut conflict: Option<String> = None;
        let mut detail = String::new();
        let mut merge = false;

        if canonical_like(src) == canonical_like(dest) {
            conflict = Some("same_file".into());
            detail = "source and destination are the same".into();
        } else if !self.seen_dest.insert(dest.to_path_buf()) {
            conflict = Some("duplicate".into());
            detail = "another source item maps to this destination".into();
        } else if let Ok(meta) = fs::symlink_metadata(dest) {
            let dest_is_dir = meta.is_dir();
            match kind {
                EntryKind::Dir if dest_is_dir => merge = true,
                EntryKind::Dir => {
                    conflict = Some("type_mismatch".into());
                    detail = "a file already exists where this folder goes".into();
                }
                _ if dest_is_dir => {
                    conflict = Some("type_mismatch".into());
                    detail = "a folder already exists where this file goes".into();
                }
                _ => {
                    conflict = Some("exists".into());
                    detail = format!("destination exists ({} bytes)", meta.len());
                }
            }
        }

        if kind == EntryKind::File {
            self.total_files += 1;
            self.total_bytes = self.total_bytes.saturating_add(size);
        }
        let index = self.entries.len();
        self.entries.push(PlanEntry {
            index,
            src: src.display().to_string(),
            dest: dest.display().to_string(),
            kind,
            size,
            conflict,
            conflict_detail: detail,
            merge,
            link_target,
        });
    }

    fn walk_dir(&mut self, src_dir: &Path, dest_dir: &Path) {
        let read = match fs::read_dir(src_dir) {
            Ok(r) => r,
            Err(e) => {
                self.errors
                    .push(format!("cannot read folder {}: {e}", src_dir.display()));
                return;
            }
        };
        let mut items: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
        items.sort();
        for item in items {
            if self.entries.len() >= MAX_ENTRIES {
                self.errors.push(format!(
                    "stopped at {MAX_ENTRIES} items — split the job into smaller parts"
                ));
                return;
            }
            let name = match item.file_name() {
                Some(n) => n.to_os_string(),
                None => continue,
            };
            let dest = dest_dir.join(&name);
            let meta = match fs::symlink_metadata(&item) {
                Ok(m) => m,
                Err(e) => {
                    self.errors
                        .push(format!("cannot stat {}: {e}", item.display()));
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                let target = fs::read_link(&item)
                    .map(|t| t.display().to_string())
                    .unwrap_or_default();
                self.push(&item, &dest, EntryKind::Symlink, 0, target);
            } else if meta.is_dir() {
                self.push(&item, &dest, EntryKind::Dir, 0, String::new());
                self.walk_dir(&item, &dest);
            } else if meta.is_file() {
                self.push(&item, &dest, EntryKind::File, meta.len(), String::new());
            } else {
                self.errors.push(format!(
                    "skipped special file {} (not a regular file/folder/link)",
                    item.display()
                ));
            }
        }
    }
}

/// Build a copy/move plan. Reads metadata only — writes nothing.
pub fn plan_copy(sources: &[String], dest_dir: &str, mode: &str) -> Result<Plan, String> {
    if sources.is_empty() {
        return Err("no source files or folders selected".into());
    }
    if dest_dir.trim().is_empty() {
        return Err("no destination folder selected".into());
    }
    let mode = if mode == "move" { "move" } else { "copy" };
    let dest_abs = absolutize(Path::new(dest_dir.trim()));
    let dest_canon = canonical_like(&dest_abs);
    let dest_will_create = !dest_abs.exists();
    if dest_abs.exists() && !dest_abs.is_dir() {
        return Err(format!(
            "destination {} exists and is not a folder",
            dest_abs.display()
        ));
    }

    let mut planner = Planner {
        entries: Vec::new(),
        errors: Vec::new(),
        seen_dest: HashSet::new(),
        total_bytes: 0,
        total_files: 0,
    };

    for source in sources {
        let src_abs = absolutize(Path::new(source.trim()));
        let meta = match fs::symlink_metadata(&src_abs) {
            Ok(m) => m,
            Err(e) => {
                planner
                    .errors
                    .push(format!("source not found {}: {e}", src_abs.display()));
                continue;
            }
        };
        let name = match src_abs.file_name() {
            Some(n) => n.to_os_string(),
            None => {
                planner
                    .errors
                    .push(format!("cannot copy {} (no file name)", src_abs.display()));
                continue;
            }
        };
        let src_canon = canonical_like(&src_abs);
        if meta.is_dir() && !meta.file_type().is_symlink() {
            if dest_canon == src_canon || is_inside(&dest_canon, &src_canon) {
                return Err(format!(
                    "destination {} is inside source folder {} — copying a folder into itself is refused",
                    dest_abs.display(),
                    src_abs.display()
                ));
            }
        }
        let dest = dest_abs.join(&name);
        if meta.file_type().is_symlink() {
            let target = fs::read_link(&src_abs)
                .map(|t| t.display().to_string())
                .unwrap_or_default();
            planner.push(&src_abs, &dest, EntryKind::Symlink, 0, target);
        } else if meta.is_dir() {
            planner.push(&src_abs, &dest, EntryKind::Dir, 0, String::new());
            planner.walk_dir(&src_abs, &dest);
        } else if meta.is_file() {
            planner.push(&src_abs, &dest, EntryKind::File, meta.len(), String::new());
        } else {
            planner.errors.push(format!(
                "skipped special file {} (not a regular file/folder/link)",
                src_abs.display()
            ));
        }
    }

    if planner.entries.is_empty() {
        let why = if planner.errors.is_empty() {
            "nothing to copy".to_string()
        } else {
            planner.errors.join("; ")
        };
        return Err(why);
    }
    let conflict_count = planner
        .entries
        .iter()
        .filter(|e| e.conflict.is_some())
        .count();
    Ok(Plan {
        sources: sources.to_vec(),
        dest_dir: dest_abs.display().to_string(),
        mode: mode.into(),
        dest_will_create,
        total_files: planner.total_files,
        total_bytes: planner.total_bytes,
        conflict_count,
        errors: planner.errors,
        entries: planner.entries,
    })
}

// ---------------------------------------------------------------- execute

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolution {
    pub index: usize,
    /// "skip" | "overwrite" | "rename"
    pub action: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub index: usize,
    pub files_done: usize,
    pub files_total: usize,
    pub file_bytes_done: u64,
    pub file_size: u64,
    pub total_bytes_done: u64,
    pub total_bytes: u64,
    pub src: String,
    pub dest: String,
    /// "copying" | "verifying" | "done"
    pub phase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileResult {
    pub index: usize,
    pub src: String,
    pub dest: String,
    pub kind: EntryKind,
    /// copied | renamed | merged | skipped | failed | cancelled | not_started
    pub status: String,
    pub bytes: u64,
    pub verified: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCandidate {
    pub src: String,
    pub dest: String,
    pub kind: EntryKind,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub mode: String,
    pub cancelled: bool,
    pub results: Vec<FileResult>,
    pub copied: usize,
    pub renamed: usize,
    pub skipped: usize,
    pub failed: usize,
    pub bytes_copied: u64,
    pub elapsed_ms: u64,
    /// Move only: verified copies whose originals may be deleted after
    /// a separate preview + confirm. Empty for copy mode.
    pub delete_candidates: Vec<DeleteCandidate>,
    /// Move only: source folders (deepest first) to remove if empty
    /// after the original files are deleted.
    pub source_dirs: Vec<String>,
}

/// FNV-1a 64-bit. Integrity check against truncated/corrupted copies,
/// not a cryptographic hash.
struct Hasher(u64);
impl Hasher {
    fn new() -> Self {
        Hasher(0xcbf2_9ce4_8422_2325)
    }
    fn update(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

fn hash_file(path: &Path, cancel: &AtomicBool) -> io::Result<Option<u64>> {
    let mut f = File::open(path)?;
    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(Some(hasher.0))
}

/// "name.ext" -> "name (1).ext", then (2), (3)... avoiding both disk
/// and already-planned destinations.
pub fn unique_rename(dest: &Path, taken: &HashSet<PathBuf>) -> PathBuf {
    let parent = dest.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let file_name = dest
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let (stem, ext) = match file_name.rfind('.') {
        Some(pos) if pos > 0 => (file_name[..pos].to_string(), file_name[pos..].to_string()),
        _ => (file_name.clone(), String::new()),
    };
    for n in 1..100_000 {
        let candidate = parent.join(format!("{stem} ({n}){ext}"));
        if !candidate.exists() && !taken.contains(&candidate) {
            return candidate;
        }
    }
    parent.join(format!("{stem} ({}){ext}", std::process::id()))
}

fn stamp_from_src(src: &Path, dest_file: &File) {
    if let Ok(meta) = fs::metadata(src) {
        let _ = dest_file.set_permissions(meta.permissions());
        let mut times = FileTimes::new();
        if let Ok(m) = meta.modified() {
            times = times.set_modified(m);
        }
        if let Ok(a) = meta.accessed() {
            times = times.set_accessed(a);
        }
        let _ = dest_file.set_times(times);
    }
}

enum CopyOne {
    Done { hash: u64 },
    Cancelled,
    Failed(String),
}

#[allow(clippy::too_many_arguments)]
fn copy_one_file(
    entry: &PlanEntry,
    final_dest: &Path,
    cancel: &AtomicBool,
    on_chunk: &mut dyn FnMut(u64),
) -> CopyOne {
    let src = Path::new(&entry.src);
    let parent = match final_dest.parent() {
        Some(p) => p.to_path_buf(),
        None => return CopyOne::Failed("destination has no parent folder".into()),
    };
    if let Err(e) = fs::create_dir_all(&parent) {
        return CopyOne::Failed(format!("cannot create {}: {e}", parent.display()));
    }
    let tmp = parent.join(format!(
        ".omafastcopy-part-{}-{}",
        std::process::id(),
        entry.index
    ));
    let _ = fs::remove_file(&tmp);

    let mut input = match File::open(src) {
        Ok(f) => f,
        Err(e) => return CopyOne::Failed(format!("cannot open source: {e}")),
    };
    let mut output = match File::create(&tmp) {
        Ok(f) => f,
        Err(e) => return CopyOne::Failed(format!("cannot create temp file: {e}")),
    };
    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    let mut done: u64 = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&tmp);
            return CopyOne::Cancelled;
        }
        match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                hasher.update(&buf[..n]);
                if let Err(e) = output.write_all(&buf[..n]) {
                    drop(output);
                    let _ = fs::remove_file(&tmp);
                    return CopyOne::Failed(format!("write failed (disk full?): {e}"));
                }
                done += n as u64;
                on_chunk(done);
            }
            Err(e) => {
                drop(output);
                let _ = fs::remove_file(&tmp);
                return CopyOne::Failed(format!("read failed: {e}"));
            }
        }
    }
    stamp_from_src(src, &output);
    if let Err(e) = output.sync_data() {
        drop(output);
        let _ = fs::remove_file(&tmp);
        return CopyOne::Failed(format!("flush failed: {e}"));
    }
    drop(output);
    // Rename over the destination in one step: an existing destination
    // file is replaced only now that the new copy is complete.
    if let Err(e) = fs::rename(&tmp, final_dest) {
        let _ = fs::remove_file(&tmp);
        return CopyOne::Failed(format!("cannot move copy into place: {e}"));
    }
    CopyOne::Done { hash: hasher.0 }
}

/// Execute a confirmed plan. `resolutions` decides each conflict;
/// anything not listed (or listed as skip) is skipped, never overwritten.
pub fn execute(
    plan: &Plan,
    resolutions: &[Resolution],
    verify_copy: bool,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Outcome {
    let started = Instant::now();
    let verify = verify_copy || plan.mode == "move";
    let actions: HashMap<usize, String> = resolutions
        .iter()
        .map(|r| (r.index, r.action.clone()))
        .collect();
    let mut taken: HashSet<PathBuf> = plan
        .entries
        .iter()
        .map(|e| PathBuf::from(&e.dest))
        .collect();

    let mut outcome = Outcome {
        mode: plan.mode.clone(),
        cancelled: false,
        results: Vec::new(),
        copied: 0,
        renamed: 0,
        skipped: 0,
        failed: 0,
        bytes_copied: 0,
        elapsed_ms: 0,
        delete_candidates: Vec::new(),
        source_dirs: Vec::new(),
    };

    if let Err(e) = fs::create_dir_all(&plan.dest_dir) {
        for entry in &plan.entries {
            outcome.failed += 1;
            outcome.results.push(FileResult {
                index: entry.index,
                src: entry.src.clone(),
                dest: entry.dest.clone(),
                kind: entry.kind,
                status: "failed".into(),
                bytes: 0,
                verified: false,
                message: format!("cannot create destination folder: {e}"),
            });
        }
        outcome.elapsed_ms = started.elapsed().as_millis() as u64;
        return outcome;
    }

    let mut files_done = 0usize;
    let mut total_done: u64 = 0;
    let mut dirs_to_stamp: Vec<(String, String)> = Vec::new();

    for entry in &plan.entries {
        let base_result = |status: &str, dest: &Path, message: String| FileResult {
            index: entry.index,
            src: entry.src.clone(),
            dest: dest.display().to_string(),
            kind: entry.kind,
            status: status.into(),
            bytes: 0,
            verified: false,
            message,
        };

        if outcome.cancelled || cancel.load(Ordering::Relaxed) {
            outcome.cancelled = true;
            outcome.results.push(base_result(
                "not_started",
                Path::new(&entry.dest),
                "cancelled before this item started".into(),
            ));
            continue;
        }

        // Decide the final destination from the conflict resolution.
        let mut final_dest = PathBuf::from(&entry.dest);
        let mut renamed = false;
        if let Some(conflict) = &entry.conflict {
            let action = actions
                .get(&entry.index)
                .map(|s| s.as_str())
                .unwrap_or("skip");
            match action {
                "rename" if conflict != "same_file" => {
                    final_dest = unique_rename(&final_dest, &taken);
                    taken.insert(final_dest.clone());
                    renamed = true;
                }
                "overwrite" if conflict == "exists" || conflict == "duplicate" => {}
                "overwrite" if conflict == "type_mismatch" => {
                    // Only overwrite a mismatch when the destination is a
                    // file/link. Deleting a whole destination folder to
                    // put a file there is never done silently here.
                    let dest_is_dir = fs::symlink_metadata(&final_dest)
                        .map(|m| m.is_dir())
                        .unwrap_or(false);
                    if dest_is_dir || entry.kind == EntryKind::Dir {
                        outcome.skipped += 1;
                        outcome.results.push(base_result(
                            "skipped",
                            &final_dest,
                            "folder/file mismatch — overwrite refused, use rename or skip".into(),
                        ));
                        continue;
                    }
                    let _ = fs::remove_file(&final_dest);
                }
                _ => {
                    outcome.skipped += 1;
                    let why = if conflict == "same_file" {
                        "source and destination are the same — always skipped"
                    } else {
                        "conflict — skipped by your choice (default)"
                    };
                    outcome
                        .results
                        .push(base_result("skipped", &final_dest, why.into()));
                    continue;
                }
            }
        }

        match entry.kind {
            EntryKind::Dir => match fs::create_dir_all(&final_dest) {
                Ok(()) => {
                    dirs_to_stamp.push((entry.src.clone(), final_dest.display().to_string()));
                    if plan.mode == "move" {
                        outcome.source_dirs.push(entry.src.clone());
                    }
                    outcome.results.push(base_result(
                        if entry.merge { "merged" } else { "copied" },
                        &final_dest,
                        if entry.merge {
                            "folder already existed — merged".into()
                        } else {
                            String::new()
                        },
                    ));
                }
                Err(e) => {
                    outcome.failed += 1;
                    outcome.results.push(base_result(
                        "failed",
                        &final_dest,
                        format!("cannot create folder: {e}"),
                    ));
                }
            },
            EntryKind::Symlink => {
                if let Some(parent) = final_dest.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if final_dest.symlink_metadata().is_ok() {
                    let _ = fs::remove_file(&final_dest);
                }
                #[cfg(unix)]
                let made = std::os::unix::fs::symlink(&entry.link_target, &final_dest);
                #[cfg(not(unix))]
                let made: io::Result<()> =
                    Err(io::Error::new(io::ErrorKind::Unsupported, "symlinks"));
                match made {
                    Ok(()) => {
                        if renamed {
                            outcome.renamed += 1;
                        } else {
                            outcome.copied += 1;
                        }
                        if plan.mode == "move" {
                            outcome.delete_candidates.push(DeleteCandidate {
                                src: entry.src.clone(),
                                dest: final_dest.display().to_string(),
                                kind: entry.kind,
                                size: 0,
                            });
                        }
                        let mut r = base_result(
                            if renamed { "renamed" } else { "copied" },
                            &final_dest,
                            format!("link → {}", entry.link_target),
                        );
                        r.verified = true;
                        outcome.results.push(r);
                    }
                    Err(e) => {
                        outcome.failed += 1;
                        outcome.results.push(base_result(
                            "failed",
                            &final_dest,
                            format!("cannot create link: {e}"),
                        ));
                    }
                }
            }
            EntryKind::File => {
                let src_s = entry.src.clone();
                let dest_s = final_dest.display().to_string();
                let emit = |file_done: u64,
                            phase: &str,
                            files_done: usize,
                            total_done: u64,
                            progress: &mut dyn FnMut(Progress)| {
                    progress(Progress {
                        index: entry.index,
                        files_done,
                        files_total: plan.total_files,
                        file_bytes_done: file_done,
                        file_size: entry.size,
                        total_bytes_done: total_done + file_done,
                        total_bytes: plan.total_bytes,
                        src: src_s.clone(),
                        dest: dest_s.clone(),
                        phase: phase.into(),
                    });
                };
                emit(0, "copying", files_done, total_done, progress);
                let result = {
                    let mut on_chunk = |done: u64| {
                        progress(Progress {
                            index: entry.index,
                            files_done,
                            files_total: plan.total_files,
                            file_bytes_done: done,
                            file_size: entry.size,
                            total_bytes_done: total_done + done,
                            total_bytes: plan.total_bytes,
                            src: src_s.clone(),
                            dest: dest_s.clone(),
                            phase: "copying".into(),
                        });
                    };
                    copy_one_file(entry, &final_dest, cancel, &mut on_chunk)
                };
                match result {
                    CopyOne::Cancelled => {
                        outcome.cancelled = true;
                        outcome.results.push(base_result(
                            "cancelled",
                            &final_dest,
                            "cancelled — partial copy removed, destination untouched".into(),
                        ));
                    }
                    CopyOne::Failed(msg) => {
                        outcome.failed += 1;
                        outcome
                            .results
                            .push(base_result("failed", &final_dest, msg));
                    }
                    CopyOne::Done { hash } => {
                        let mut verified = false;
                        let mut message = String::new();
                        if verify {
                            emit(entry.size, "verifying", files_done, total_done, progress);
                            match hash_file(&final_dest, cancel) {
                                Ok(Some(dest_hash)) if dest_hash == hash => {
                                    verified = true;
                                }
                                Ok(Some(_)) => {
                                    message = "verify FAILED — copy does not match source".into();
                                }
                                Ok(None) => {
                                    outcome.cancelled = true;
                                    message = "cancelled during verify — copy kept, \
                                               original NOT marked for deletion"
                                        .into();
                                }
                                Err(e) => {
                                    message = format!("verify could not read copy: {e}");
                                }
                            }
                        }
                        files_done += 1;
                        total_done += entry.size;
                        outcome.bytes_copied += entry.size;
                        if renamed {
                            outcome.renamed += 1;
                        } else {
                            outcome.copied += 1;
                        }
                        // A move original may only be deleted when the
                        // copy verified. Unverified = stays put.
                        if plan.mode == "move" && verified {
                            outcome.delete_candidates.push(DeleteCandidate {
                                src: entry.src.clone(),
                                dest: dest_s.clone(),
                                kind: entry.kind,
                                size: entry.size,
                            });
                        }
                        let mut r = base_result(
                            if renamed { "renamed" } else { "copied" },
                            &final_dest,
                            message,
                        );
                        r.bytes = entry.size;
                        r.verified = verified;
                        outcome.results.push(r);
                        emit(
                            entry.size,
                            "done",
                            files_done,
                            total_done - entry.size,
                            progress,
                        );
                    }
                }
            }
        }
    }

    // Folder timestamps/permissions last, deepest first, so creating
    // children does not disturb them afterwards.
    dirs_to_stamp.sort_by_key(|(_, dest)| std::cmp::Reverse(dest.matches('/').count()));
    for (src, dest) in &dirs_to_stamp {
        if let Ok(f) = File::open(dest) {
            stamp_from_src(Path::new(src), &f);
        }
    }
    outcome
        .source_dirs
        .sort_by_key(|d| std::cmp::Reverse(d.matches('/').count()));
    outcome.source_dirs.dedup();
    outcome.elapsed_ms = started.elapsed().as_millis() as u64;
    outcome
}

// ---------------------------------------------------------- delete originals

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteOutcome {
    pub deleted: usize,
    pub dirs_removed: usize,
    pub dirs_kept: usize,
    pub problems: Vec<String>,
}

/// Delete move originals. Called only after the UI showed these exact
/// candidates and the user confirmed. Each destination is re-checked
/// (exists, same size) immediately before its source is removed.
pub fn delete_originals(candidates: &[DeleteCandidate], source_dirs: &[String]) -> DeleteOutcome {
    let mut out = DeleteOutcome {
        deleted: 0,
        dirs_removed: 0,
        dirs_kept: 0,
        problems: Vec::new(),
    };
    for cand in candidates {
        let dest = Path::new(&cand.dest);
        let dest_ok = match cand.kind {
            EntryKind::Symlink => dest.symlink_metadata().is_ok(),
            _ => fs::metadata(dest)
                .map(|m| m.is_file() && m.len() == cand.size)
                .unwrap_or(false),
        };
        if !dest_ok {
            out.problems.push(format!(
                "kept {} — destination {} is missing or changed size",
                cand.src, cand.dest
            ));
            continue;
        }
        if canonical_like(Path::new(&cand.src)) == canonical_like(dest) {
            out.problems
                .push(format!("kept {} — same as destination", cand.src));
            continue;
        }
        match fs::remove_file(&cand.src) {
            Ok(()) => out.deleted += 1,
            Err(e) => out
                .problems
                .push(format!("could not delete {}: {e}", cand.src)),
        }
    }
    // Source folders deepest first; remove_dir only succeeds when empty,
    // so folders still holding skipped/failed files are kept.
    let mut dirs: Vec<&String> = source_dirs.iter().collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.matches('/').count()));
    dirs.dedup();
    for dir in dirs {
        match fs::remove_dir(dir) {
            Ok(()) => out.dirs_removed += 1,
            Err(_) => out.dirs_kept += 1,
        }
    }
    out
}

pub fn now_stamp() -> String {
    // Seconds since epoch as a plain stamp for logs; UI formats times.
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default()
}
