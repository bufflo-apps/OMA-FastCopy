use omafastcopy_core::{
    data_dir, delete_originals, execute, load_store, plan_copy, save_store, DeleteOutcome, Outcome,
    Plan, Progress, Resolution, Settings, Store,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Emitter;

struct AppState {
    store: Mutex<Store>,
    dir: PathBuf,
    /// Files/folders passed on the command line (file manager "Open
    /// With"). They only pre-fill the source list — nothing runs until
    /// the user previews and confirms.
    initial_paths: Vec<String>,
    /// The last previewed plan. Start runs exactly this plan.
    plan: Mutex<Option<Plan>>,
    /// The last finished outcome; move delete candidates live here so
    /// the UI cannot invent its own deletion list.
    outcome: Mutex<Option<Outcome>>,
    cancel: Arc<AtomicBool>,
    running: AtomicBool,
}

#[derive(Serialize, Clone)]
struct StateView {
    settings: Settings,
    data_path: String,
    initial_paths: Vec<String>,
}

fn which(bin: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {bin}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn is_arch() -> bool {
    which("pacman") && !which("apt")
}

fn run_cmd(argv: &[String]) -> Result<String, String> {
    if argv.is_empty() {
        return Err("empty command".into());
    }
    match Command::new(&argv[0]).args(&argv[1..]).output() {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).to_string()),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("{} exited with {}", argv[0], out.status)
            } else {
                format!("{}: {}", argv[0], err)
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{} is not installed", argv[0]))
        }
        Err(e) => Err(format!("{}: {e}", argv[0])),
    }
}

fn persist(state: &AppState, store: &Store) {
    let _ = save_store(&state.dir, store);
}

fn view(state: &AppState) -> StateView {
    let store = state.store.lock().unwrap();
    StateView {
        settings: store.settings.clone(),
        data_path: state.dir.join("state.json").display().to_string(),
        initial_paths: state.initial_paths.clone(),
    }
}

#[tauri::command]
fn get_state(state: tauri::State<'_, Arc<AppState>>) -> StateView {
    view(&state)
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, Arc<AppState>>,
    mut settings: Settings,
) -> Result<StateView, String> {
    settings.normalize();
    {
        let mut store = state.store.lock().unwrap();
        store.settings = settings;
        persist(&state, &store);
    }
    Ok(view(&state))
}

fn picker_start(current: &str) -> String {
    if PathBuf::from(current).is_dir() {
        current.to_string()
    } else {
        std::env::var("HOME").unwrap_or_else(|_| ".".into())
    }
}

fn picker_missing_error() -> String {
    format!(
        "No file picker found (kdialog/zenity). Type or drop paths instead, or install: {}",
        if is_arch() {
            "sudo pacman -S kdialog"
        } else {
            "sudo apt install kdialog"
        }
    )
}

/// Folder picker via kdialog (KDE) or zenity. None = user cancelled.
#[tauri::command]
async fn pick_folder_cmd(current: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = picker_start(&current);
        if which("kdialog") {
            return match run_cmd(&["kdialog".into(), "--getexistingdirectory".into(), start]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--directory".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        Err(picker_missing_error())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Multi-file picker via kdialog or zenity. Empty = user cancelled.
#[tauri::command]
async fn pick_files_cmd(current: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = picker_start(&current);
        if which("kdialog") {
            return match run_cmd(&[
                "kdialog".into(),
                "--getopenfilename".into(),
                start,
                "--multiple".into(),
                "--separate-output".into(),
            ]) {
                Ok(out) => Ok(out
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()),
                Err(_) => Ok(Vec::new()),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--multiple".into(),
                "--separator=\n".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => Ok(out
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()),
                Err(_) => Ok(Vec::new()),
            };
        }
        Err(picker_missing_error())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Preview: build the plan and keep it. Writes nothing.
#[tauri::command]
async fn plan_cmd(
    state: tauri::State<'_, Arc<AppState>>,
    sources: Vec<String>,
    dest_dir: String,
    mode: String,
) -> Result<Plan, String> {
    let plan = tauri::async_runtime::spawn_blocking(move || plan_copy(&sources, &dest_dir, &mode))
        .await
        .map_err(|e| e.to_string())??;
    *state.plan.lock().unwrap() = Some(plan.clone());
    *state.outcome.lock().unwrap() = None;
    Ok(plan)
}

/// Run the previewed plan with the user's conflict resolutions.
/// Emits "copy-progress" (throttled) while it works.
#[tauri::command]
async fn start_cmd(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    resolutions: Vec<Resolution>,
    verify_copy: bool,
) -> Result<Outcome, String> {
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("a copy is already running".into());
    }
    let plan = match state.plan.lock().unwrap().clone() {
        Some(p) => p,
        None => {
            state.running.store(false, Ordering::SeqCst);
            return Err("preview first — there is no plan to run".into());
        }
    };
    state.cancel.store(false, Ordering::SeqCst);
    let cancel = state.cancel.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit = Instant::now() - Duration::from_millis(200);
        let mut last_index = usize::MAX;
        execute(
            &plan,
            &resolutions,
            verify_copy,
            &cancel,
            &mut |p: Progress| {
                let now = Instant::now();
                if p.index != last_index
                    || p.phase != "copying"
                    || now.duration_since(last_emit) >= Duration::from_millis(80)
                {
                    last_emit = now;
                    last_index = p.index;
                    let _ = app.emit("copy-progress", p);
                }
            },
        )
    })
    .await
    .map_err(|e| e.to_string())?;
    state.running.store(false, Ordering::SeqCst);
    *state.outcome.lock().unwrap() = Some(outcome.clone());
    Ok(outcome)
}

#[tauri::command]
fn cancel_cmd(state: tauri::State<'_, Arc<AppState>>) {
    state.cancel.store(true, Ordering::SeqCst);
}

/// Delete move originals from the stored outcome. The UI calls this
/// only after showing the candidate list and getting a confirm click;
/// the core re-checks every destination before deleting its source.
#[tauri::command]
async fn delete_originals_cmd(
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<DeleteOutcome, String> {
    if state.running.load(Ordering::SeqCst) {
        return Err("wait for the copy to finish first".into());
    }
    let outcome = state
        .outcome
        .lock()
        .unwrap()
        .clone()
        .ok_or("nothing to delete — run a move first")?;
    if outcome.delete_candidates.is_empty() {
        return Err("no verified originals to delete".into());
    }
    let result = tauri::async_runtime::spawn_blocking(move || {
        delete_originals(&outcome.delete_candidates, &outcome.source_dirs)
    })
    .await
    .map_err(|e| e.to_string())?;
    // One deletion pass per outcome; a second click does nothing.
    if let Some(stored) = state.outcome.lock().unwrap().as_mut() {
        stored.delete_candidates.clear();
        stored.source_dirs.clear();
    }
    Ok(result)
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(&path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("xdg-open: {e}"))
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    let dir = data_dir();
    let store = load_store(&dir);
    // Files/folders from the command line (file manager "Open With").
    let initial_paths: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .filter(|a| PathBuf::from(a).exists())
        .collect();
    let state = Arc::new(AppState {
        store: Mutex::new(store),
        dir,
        initial_paths,
        plan: Mutex::new(None),
        outcome: Mutex::new(None),
        cancel: Arc::new(AtomicBool::new(false)),
        running: AtomicBool::new(false),
    });
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            pick_folder_cmd,
            pick_files_cmd,
            plan_cmd,
            start_cmd,
            cancel_cmd,
            delete_originals_cmd,
            open_path,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-FastCopy");
}
