"use strict";
const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;
const DEMO = !invoke;

const THEMES = ["caramel","beige-pink","lavender","clean-white","light-gray","slate",
  "dark-green","navy","dark-gray","black"];

const I18N = {
  en: {
    menuFile:"File", menuEdit:"Edit", menuTools:"Tools", menuHelp:"Help",
    addFiles:"Add files…", addFolder:"Add folder…", pickDest:"Choose destination…",
    quit:"Quit", selectAll:"Select all sources", removeSelected:"Remove selected",
    clearSources:"Clear source list", openDest:"Open destination folder",
    settings:"Settings", about:"About", modeCopy:"Copy", modeMove:"Move",
    addFilesShort:"Add files", addFolderShort:"Add folder",
    verifyCopy:"Verify after copy", preview:"Preview…",
    sources:"Source files & folders", destination:"Destination folder",
    browse:"Browse…", open:"Open",
    sourceHint:"Drop files or folders anywhere on this window, or use Add files / Add folder. Nothing is copied until you preview and confirm.",
    safetyTitle:"How it stays safe",
    safety1:"Preview first: every file, size and conflict is shown before anything is written.",
    safety2:"Conflicts default to Skip. Overwrite or Rename only when you choose it.",
    safety3:"Overwriting copies to a temp file first, so Cancel never leaves a half-written file.",
    safety4:"Move verifies each copy (size + content) and asks again before deleting originals.",
    applyAll:"All conflicts:", actSkip:"Skip", actOverwrite:"Overwrite", actRename:"Rename",
    cancel:"Cancel", overall:"Overall", currentFile:"Current file",
    statFiles:"Files", statBytes:"Copied", statSpeed:"Speed", statEta:"Remaining",
    statElapsed:"Elapsed", cancelJob:"Cancel", close:"Close",
    deleteTitle:"Delete originals?", keepOriginals:"Keep originals",
    deleteConfirm:"Delete originals", theme:"Theme", language:"Language",
    saveClose:"Save & Close",
    aboutText:"Fast file copy and move for Linux, in the spirit of FastCopy. Pick sources and a destination, preview every file and conflict, then confirm. Progress shows per-file and overall bars with speed and time remaining, and Cancel is always available. Move verifies each copy before offering to delete the originals, and that deletion asks once more with the exact list. Permissions and timestamps are preserved; links are copied as links. No queue, sync or scheduling in this version.",
    searchPh:"Filter source list…", destPh:"Destination folder path (type, browse, or drop a folder with Alt held is not needed — just type/browse)",
    emptySources:"No sources yet.\nDrop files or folders here, or click Add files / Add folder.",
    countSources:(n)=>`${n} source item(s)`,
    modeHintCopy:"Copy keeps the originals where they are.",
    modeHintMove:"Move copies, verifies every file, then asks before deleting the originals. Verification is always on for Move.",
    needSources:"Add at least one source file or folder first.",
    needDest:"Choose a destination folder first.",
    previewTitleCopy:"Copy preview — nothing written yet",
    previewTitleMove:"Move preview — nothing written yet",
    previewSummary:(f,b,c,dest,create)=>`${f} file(s), ${b} → ${dest}${create?" (folder will be created)":""} · ${c} conflict(s)`,
    startCopy:"Copy now", startMove:"Move now",
    conflictExists:"already exists", conflictMismatch:"file/folder mismatch",
    conflictSame:"same as source — always skipped", conflictDup:"duplicate destination",
    mergeNote:"folder exists — will merge",
    moreRows:(n)=>`… and ${n} more item(s) (all included when you start)`,
    progressCopy:"Copying…", progressMove:"Moving (copy + verify)…",
    verifying:"verifying", cancelling:"Cancelling…",
    resultDone:"Done", resultCancelled:"Cancelled", planning:"Scanning files for preview…", deleting:"Deleting verified originals…", planDone:(n)=>`Preview ready: ${n} file(s)`, failed:"Failed",
    resultSummary:(o)=>`Copied ${o.copied} · Renamed ${o.renamed} · Skipped ${o.skipped} · Failed ${o.failed} · ${o.bytes} in ${o.time}`,
    deleteBtn:(n)=>`Delete ${n} verified original(s)…`,
    deleteSummary:(n,d)=>`These ${n} original(s) were copied and verified. Deleting cannot be undone.${d?` ${d} source folder(s) will also be removed if empty.`:""} Skipped or failed items are never listed here.`,
    deletedResult:(d,dirs,kept)=>`Deleted ${d} original(s), removed ${dirs} empty source folder(s)${kept?`, kept ${kept} folder(s) that still hold files`:""}.`,
    keptOriginals:"Originals kept. The copies are in the destination folder.",
    statusReady:"Ready", statusRunning:"Working…",
    added:(n)=>`Added ${n} source item(s)`,
    demoNote:"Demo preview (not running in the app) — buttons show sample data only.",
  },
  ko: {
    menuFile:"파일", menuEdit:"편집", menuTools:"도구", menuHelp:"도움말",
    addFiles:"파일 추가…", addFolder:"폴더 추가…", pickDest:"도착 폴더 선택…",
    quit:"종료", selectAll:"출발 전체 선택", removeSelected:"선택 제거",
    clearSources:"출발 목록 비우기", openDest:"도착 폴더 열기",
    settings:"설정", about:"정보", modeCopy:"복사", modeMove:"이동",
    addFilesShort:"파일 추가", addFolderShort:"폴더 추가",
    verifyCopy:"복사 후 검증", preview:"미리보기…",
    sources:"출발 파일·폴더", destination:"도착 폴더",
    browse:"찾아보기…", open:"열기",
    sourceHint:"파일이나 폴더를 이 창 아무 곳에나 끌어다 놓거나, 파일 추가/폴더 추가를 쓰세요. 미리보기에서 확인하기 전에는 아무것도 복사되지 않습니다.",
    safetyTitle:"안전하게 동작하는 방식",
    safety1:"미리보기 먼저: 쓰기 전에 모든 파일·크기·충돌을 보여줍니다.",
    safety2:"충돌 기본값은 건너뛰기입니다. 덮어쓰기/이름변경은 직접 고를 때만 합니다.",
    safety3:"덮어쓰기는 임시 파일에 먼저 복사하므로 취소해도 반쪽 파일이 남지 않습니다.",
    safety4:"이동은 복사본을 검증(크기+내용)한 뒤, 원본 삭제 전에 다시 물어봅니다.",
    applyAll:"충돌 전체:", actSkip:"건너뛰기", actOverwrite:"덮어쓰기", actRename:"이름변경",
    cancel:"취소", overall:"전체", currentFile:"현재 파일",
    statFiles:"파일", statBytes:"복사됨", statSpeed:"속도", statEta:"남은 시간",
    statElapsed:"걸린 시간", cancelJob:"취소", close:"닫기",
    deleteTitle:"원본을 삭제할까요?", keepOriginals:"원본 유지",
    deleteConfirm:"원본 삭제", theme:"테마", language:"언어",
    saveClose:"저장하고 닫기",
    aboutText:"FastCopy 방식의 리눅스 파일 복사·이동 프로그램입니다. 출발과 도착을 고르고, 모든 파일과 충돌을 미리 본 뒤 확인하면 실행됩니다. 파일별·전체 진행률과 속도, 남은 시간이 표시되고 언제든 취소할 수 있습니다. 이동은 복사본을 검증한 뒤에만 원본 삭제를 제안하며, 삭제 전 정확한 목록으로 한 번 더 확인합니다. 권한과 시간 정보는 유지되고 링크는 링크로 복사됩니다. 이 버전에는 큐·동기화·예약이 없습니다.",
    searchPh:"출발 목록에서 찾기…", destPh:"도착 폴더 경로 (직접 입력하거나 찾아보기)",
    emptySources:"아직 출발이 없습니다.\n파일이나 폴더를 여기에 끌어다 놓거나 파일 추가/폴더 추가를 누르세요.",
    countSources:(n)=>`출발 ${n}개`,
    modeHintCopy:"복사는 원본을 그대로 둡니다.",
    modeHintMove:"이동은 복사하고 모든 파일을 검증한 뒤, 원본 삭제 전에 다시 물어봅니다. 이동에서는 검증이 항상 켜집니다.",
    needSources:"먼저 출발 파일이나 폴더를 하나 이상 추가하세요.",
    needDest:"먼저 도착 폴더를 선택하세요.",
    previewTitleCopy:"복사 미리보기 — 아직 아무것도 쓰지 않았습니다",
    previewTitleMove:"이동 미리보기 — 아직 아무것도 쓰지 않았습니다",
    previewSummary:(f,b,c,dest,create)=>`파일 ${f}개, ${b} → ${dest}${create?" (폴더 새로 만듦)":""} · 충돌 ${c}개`,
    startCopy:"지금 복사", startMove:"지금 이동",
    conflictExists:"이미 있음", conflictMismatch:"파일/폴더 종류가 다름",
    conflictSame:"출발과 같음 — 항상 건너뜀", conflictDup:"도착 이름 중복",
    mergeNote:"폴더 있음 — 합쳐짐",
    moreRows:(n)=>`… 외 ${n}개 (시작하면 전부 포함됩니다)`,
    progressCopy:"복사 중…", progressMove:"이동 중 (복사+검증)…",
    verifying:"검증 중", cancelling:"취소 중…",
    resultDone:"완료", resultCancelled:"취소됨", planning:"미리보기 파일 스캔 중…", deleting:"검증된 원본 삭제 중…", planDone:(n)=>`미리보기 완료: 파일 ${n}개`, failed:"실패했어요",
    resultSummary:(o)=>`복사 ${o.copied} · 이름변경 ${o.renamed} · 건너뜀 ${o.skipped} · 실패 ${o.failed} · ${o.bytes}, ${o.time}`,
    deleteBtn:(n)=>`검증된 원본 ${n}개 삭제…`,
    deleteSummary:(n,d)=>`아래 원본 ${n}개는 복사·검증이 끝났습니다. 삭제하면 되돌릴 수 없습니다.${d?` 비게 되는 출발 폴더 ${d}개도 함께 지웁니다.`:""} 건너뛴 항목과 실패한 항목은 여기에 없습니다.`,
    deletedResult:(d,dirs,kept)=>`원본 ${d}개 삭제, 빈 출발 폴더 ${dirs}개 제거${kept?`, 파일이 남아 폴더 ${kept}개 유지`:""}.`,
    keptOriginals:"원본을 유지했습니다. 복사본은 도착 폴더에 있습니다.",
    statusReady:"준비됨", statusRunning:"작업 중…",
    added:(n)=>`출발 ${n}개 추가됨`,
    demoNote:"데모 미리보기(앱 밖) — 버튼은 샘플 데이터만 보여줍니다.",
  },
};

let lang = "en";
const t = (key, ...args) => {
  const v = I18N[lang][key] ?? I18N.en[key] ?? key;
  return typeof v === "function" ? v(...args) : v;
};

const $ = (id) => document.getElementById(id);
const state = {
  settings: { theme: "caramel", language: "en", mode: "copy", last_dest: "", verify_copy: false },
  dataPath: "",
  sources: [],
  selected: new Set(),
  plan: null,
  outcome: null,
  running: false,
  jobStart: 0,
  speedSamples: [],
};

function fmtBytes(n) {
  if (!n) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = n, u = 0;
  while (v >= 1024 && u < units.length - 1) { v /= 1024; u++; }
  return `${v >= 100 ? v.toFixed(0) : v.toFixed(1)} ${units[u]}`;
}
function fmtTime(sec) {
  if (!isFinite(sec) || sec < 0) return "–";
  sec = Math.round(sec);
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  if (h) return `${h}h ${m}m`;
  if (m) return `${m}m ${s}s`;
  return `${s}s`;
}
function baseName(p) { return p.split("/").filter(Boolean).pop() || p; }
function kindIcon(kind) { return kind === "dir" ? "📁" : kind === "symlink" ? "🔗" : "📄"; }
function esc(s) {
  return String(s).replace(/[&<>"']/g, (c) =>
    ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

let toastTimer = null;
function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add("hidden"), 4200);
}

// --- common progress status window: task name, current item, real % or indeterminate ---
function progEnsure() {
  if (document.getElementById("progOverlay")) return;
  const d = document.createElement("div");
  d.id = "progOverlay"; d.hidden = true;
  d.innerHTML = '<div class="prog-card" role="status" aria-live="polite">' +
    '<div class="prog-title" id="progTitle"></div>' +
    '<div class="prog-item" id="progItem"></div>' +
    '<div class="prog-track"><div class="prog-fill indet" id="progFill"></div></div>' +
    '<div class="prog-meta"><span id="progPct"></span><span id="progCount"></span></div></div>';
  document.body.appendChild(d);
}
function progShow(title, item, total) {
  progEnsure();
  document.getElementById("progTitle").textContent = title || "";
  const it = document.getElementById("progItem");
  it.textContent = item || ""; it.title = item || "";
  const fill = document.getElementById("progFill");
  fill.className = "prog-fill indet"; fill.style.width = "";
  document.getElementById("progPct").textContent = "";
  document.getElementById("progCount").textContent = total ? `0 / ${total}` : "";
  document.getElementById("progOverlay").hidden = false;
}
function progUpdate(done, total, item) {
  progEnsure();
  if (item !== undefined) {
    const it = document.getElementById("progItem");
    it.textContent = item || ""; it.title = item || "";
  }
  const fill = document.getElementById("progFill");
  if (total > 0) {
    const pct = Math.min(100, Math.round(done * 100 / total));
    fill.className = "prog-fill"; fill.style.width = pct + "%";
    document.getElementById("progPct").textContent = pct + "%";
    document.getElementById("progCount").textContent = `${done} / ${total}`;
  } else {
    fill.className = "prog-fill indet"; fill.style.width = "";
    document.getElementById("progPct").textContent = "";
    document.getElementById("progCount").textContent = "";
  }
}
function progHide() {
  const d = document.getElementById("progOverlay");
  if (d) d.hidden = true;
}
function warn(msg) {
  const el = $("warnBar");
  if (!msg) { el.classList.add("hidden"); el.textContent = ""; return; }
  el.textContent = msg;
  el.classList.remove("hidden");
}
function resultNote(msg) {
  const el = $("resultBar");
  if (!msg) { el.classList.add("hidden"); el.textContent = ""; return; }
  el.textContent = msg;
  el.classList.remove("hidden");
}

async function call(cmd, args) {
  if (DEMO) return demoCall(cmd, args);
  return invoke(cmd, args);
}

// ------------------------------------------------------------- demo data
const DEMO_PLAN = {
  sources: ["/home/user/Photos", "/home/user/report.pdf"],
  dest_dir: "/media/backup", mode: "copy", dest_will_create: false,
  total_files: 4, total_bytes: 8_400_000, conflict_count: 1, errors: [],
  entries: [
    { index: 0, src: "/home/user/Photos", dest: "/media/backup/Photos", kind: "dir", size: 0, conflict: null, merge: true },
    { index: 1, src: "/home/user/Photos/IMG_001.jpg", dest: "/media/backup/Photos/IMG_001.jpg", kind: "file", size: 3_200_000, conflict: null, merge: false },
    { index: 2, src: "/home/user/Photos/IMG_002.jpg", dest: "/media/backup/Photos/IMG_002.jpg", kind: "file", size: 2_900_000, conflict: "exists", merge: false },
    { index: 3, src: "/home/user/Photos/trip.mp4", dest: "/media/backup/Photos/trip.mp4", kind: "file", size: 2_100_000, conflict: null, merge: false },
    { index: 4, src: "/home/user/report.pdf", dest: "/media/backup/report.pdf", kind: "file", size: 200_000, conflict: null, merge: false },
  ],
};
function demoCall(cmd, args) {
  if (cmd === "get_state") return Promise.resolve({
    settings: state.settings, data_path: "~/.config/omafastcopy/state.json",
    initial_paths: [],
  });
  if (cmd === "save_settings") return Promise.resolve({
    settings: args.settings, data_path: state.dataPath, initial_paths: [],
  });
  if (cmd === "plan_cmd") {
    const plan = structuredClone(DEMO_PLAN);
    plan.mode = args.mode; plan.dest_dir = args.destDir || plan.dest_dir;
    return Promise.resolve(plan);
  }
  if (cmd === "start_cmd") return new Promise((resolve) => {
    let done = 0;
    const total = DEMO_PLAN.total_bytes;
    const timer = setInterval(() => {
      done = Math.min(total, done + total / 14);
      onProgress({ index: 1, files_done: Math.floor(done / total * 4), files_total: 4,
        file_bytes_done: done % 3_200_000, file_size: 3_200_000,
        total_bytes_done: done, total_bytes: total,
        src: "/home/user/Photos/IMG_001.jpg", dest: "/media/backup/Photos/IMG_001.jpg",
        phase: "copying" });
      if (done >= total) {
        clearInterval(timer);
        resolve({ mode: state.settings.mode, cancelled: false, copied: 3, renamed: 0,
          skipped: 1, failed: 0, bytes_copied: total, elapsed_ms: 2800,
          delete_candidates: state.settings.mode === "move"
            ? [{ src: "/home/user/report.pdf", dest: "/media/backup/report.pdf", kind: "file", size: 200000 }]
            : [],
          source_dirs: [],
          results: DEMO_PLAN.entries.map((e) => ({
            index: e.index, src: e.src, dest: e.dest, kind: e.kind,
            status: e.conflict ? "skipped" : e.kind === "dir" ? "merged" : "copied",
            bytes: e.size, verified: state.settings.mode === "move", message: "",
          })) });
      }
    }, 200);
  });
  if (cmd === "delete_originals_cmd") return Promise.resolve(
    { deleted: 1, dirs_removed: 0, dirs_kept: 0, problems: [] });
  return Promise.resolve(null);
}

// ------------------------------------------------------------- rendering
function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  $("search").placeholder = t("searchPh");
  $("destPath").placeholder = t("destPh");
  $("modeHint").textContent = state.settings.mode === "move" ? t("modeHintMove") : t("modeHintCopy");
  $("status").textContent = state.running ? t("statusRunning") : t("statusReady");
  renderSources();
}

function renderSources() {
  const q = $("search").value.trim().toLowerCase();
  const list = $("sourceList");
  list.innerHTML = "";
  let shown = 0;
  state.sources.forEach((path, i) => {
    if (q && !path.toLowerCase().includes(q)) return;
    shown++;
    const row = document.createElement("div");
    row.className = "source-item" + (state.selected.has(i) ? " selected" : "");
    row.title = path;
    row.innerHTML = `<span class="icon">${path.endsWith("/") ? "📁" : "📄"}</span>
      <span class="path">${esc(path)}</span>
      <button class="remove" title="✕">✕</button>`;
    row.addEventListener("click", (ev) => {
      if (ev.target.classList.contains("remove")) {
        state.sources.splice(i, 1);
        state.selected = new Set([...state.selected].filter((x) => x !== i)
          .map((x) => (x > i ? x - 1 : x)));
      } else if (ev.ctrlKey || ev.metaKey) {
        state.selected.has(i) ? state.selected.delete(i) : state.selected.add(i);
      } else if (ev.shiftKey && state.selected.size) {
        const last = Math.max(...state.selected);
        for (let k = Math.min(last, i); k <= Math.max(last, i); k++) state.selected.add(k);
      } else {
        state.selected = new Set([i]);
      }
      renderSources();
    });
    list.appendChild(row);
  });
  $("emptyNote").textContent = state.sources.length ? "" : t("emptySources");
  $("emptyNote").style.whiteSpace = "pre-line";
  $("sourceCount").textContent = t("countSources", state.sources.length);
  $("countBadge").textContent = t("countSources", state.sources.length);
  $("previewBtn").disabled = state.running || !state.sources.length;
}

function addSources(paths) {
  let added = 0;
  for (const p of paths || []) {
    if (p && !state.sources.includes(p)) { state.sources.push(p); added++; }
  }
  if (added) toast(t("added", added));
  renderSources();
}

async function saveSettings(patch) {
  state.settings = { ...state.settings, ...patch };
  lang = state.settings.language;
  document.documentElement.dataset.theme = state.settings.theme;
  try {
    const view = await call("save_settings", { settings: state.settings });
    if (view?.settings) state.settings = view.settings;
  } catch (e) { /* keep local settings */ }
  syncModeUi();
  applyI18n();
}

function syncModeUi() {
  const move = state.settings.mode === "move";
  $("modeCopy").classList.toggle("active", !move);
  $("modeMove").classList.toggle("active", move);
  $("verifyOn").checked = move ? true : !!state.settings.verify_copy;
  $("verifyOn").disabled = move;
  $("modeHint").textContent = move ? t("modeHintMove") : t("modeHintCopy");
}

// ------------------------------------------------------------- preview
function conflictLabel(entry) {
  if (entry.merge) return t("mergeNote");
  switch (entry.conflict) {
    case "exists": return t("conflictExists");
    case "type_mismatch": return t("conflictMismatch");
    case "same_file": return t("conflictSame");
    case "duplicate": return t("conflictDup");
    default: return "";
  }
}

async function doPreview() {
  warn("");
  resultNote("");
  if (!state.sources.length) { warn(t("needSources")); return; }
  const dest = $("destPath").value.trim();
  if (!dest) { warn(t("needDest")); $("destPath").focus(); return; }
  progShow(t("planning"), dest, state.sources.length);
  try {
    const plan = await call("plan_cmd", {
      sources: state.sources, destDir: dest, mode: state.settings.mode,
    });
    state.plan = plan;
    if (dest !== state.settings.last_dest) saveSettings({ last_dest: dest });
    showPreview(plan);
    toast(t("planDone", plan.total_files));
  } catch (e) {
    warn(String(e));
    toast(`${t("failed")}: ${e}`);
  } finally { progHide(); }
}

const RENDER_CAP = 500;
function showPreview(plan) {
  $("previewTitle").textContent =
    plan.mode === "move" ? t("previewTitleMove") : t("previewTitleCopy");
  $("previewSummary").textContent = t("previewSummary",
    plan.total_files, fmtBytes(plan.total_bytes), plan.conflict_count,
    plan.dest_dir, plan.dest_will_create);
  const errBox = $("previewErrors");
  if (plan.errors?.length) {
    errBox.textContent = plan.errors.join("\n");
    errBox.classList.remove("hidden");
  } else errBox.classList.add("hidden");
  $("applyAll").classList.toggle("hidden", plan.conflict_count === 0);
  $("previewConfirm").textContent = plan.mode === "move" ? t("startMove") : t("startCopy");

  const list = $("previewList");
  list.innerHTML = "";
  const rows = plan.entries.slice(0, RENDER_CAP);
  for (const entry of rows) {
    const row = document.createElement("div");
    row.className = "preview-row" + (entry.conflict ? " conflict" : "");
    let control = "";
    if (entry.conflict && entry.conflict !== "same_file") {
      control = `<select data-index="${entry.index}" class="resolution">
        <option value="skip" selected>${t("actSkip")}</option>
        <option value="overwrite">${t("actOverwrite")}</option>
        <option value="rename">${t("actRename")}</option>
      </select>`;
    }
    const note = conflictLabel(entry);
    row.innerHTML = `<span class="icon">${kindIcon(entry.kind)}</span>
      <span class="paths"><div class="src" title="${esc(entry.src)}">${esc(entry.src)}</div>
      <div class="dst" title="${esc(entry.dest)}">→ ${esc(entry.dest)}</div>
      ${note ? `<div class="conflict-note">${esc(note)}</div>` : ""}</span>
      <span class="size">${entry.kind === "file" ? fmtBytes(entry.size) : ""}</span>
      ${control}`;
    list.appendChild(row);
  }
  if (plan.entries.length > RENDER_CAP) {
    const more = document.createElement("div");
    more.className = "list-note";
    more.textContent = t("moreRows", plan.entries.length - RENDER_CAP);
    list.appendChild(more);
  }
  $("previewPanel").classList.remove("hidden");
}

function collectResolutions() {
  // Conflicts beyond the render cap keep the safe default (skip):
  // the core skips anything not explicitly resolved.
  return [...document.querySelectorAll(".resolution")].map((sel) => ({
    index: Number(sel.dataset.index), action: sel.value,
  }));
}

// ------------------------------------------------------------- run
function onProgress(p) {
  const now = performance.now();
  state.speedSamples.push({ at: now, bytes: p.total_bytes_done });
  state.speedSamples = state.speedSamples.filter((s) => now - s.at < 4000);
  let speed = 0;
  if (state.speedSamples.length > 1) {
    const first = state.speedSamples[0];
    const dt = (now - first.at) / 1000;
    if (dt > 0.2) speed = (p.total_bytes_done - first.bytes) / dt;
  }
  const overallPct = p.total_bytes ? (p.total_bytes_done / p.total_bytes) * 100
    : (p.files_total ? (p.files_done / p.files_total) * 100 : 0);
  const filePct = p.file_size ? (p.file_bytes_done / p.file_size) * 100 : 100;
  $("overallBar").style.width = `${Math.min(100, overallPct).toFixed(1)}%`;
  $("overallPct").textContent = `${overallPct.toFixed(1)}%`;
  $("fileBar").style.width = `${Math.min(100, filePct).toFixed(1)}%`;
  $("filePct").textContent =
    `${fmtBytes(p.file_bytes_done)} / ${fmtBytes(p.file_size)} (${filePct.toFixed(0)}%)` +
    (p.phase === "verifying" ? ` · ${t("verifying")}` : "");
  $("currentPath").textContent = `${p.src} → ${p.dest}`;
  $("currentPath").title = `${p.src} → ${p.dest}`;
  $("statFiles").textContent = `${p.files_done} / ${p.files_total}`;
  $("statBytes").textContent = `${fmtBytes(p.total_bytes_done)} / ${fmtBytes(p.total_bytes)}`;
  $("statSpeed").textContent = speed > 0 ? `${fmtBytes(speed)}/s` : "–";
  $("statEta").textContent = speed > 0
    ? fmtTime((p.total_bytes - p.total_bytes_done) / speed) : "–";
  $("statElapsed").textContent = fmtTime((now - state.jobStart) / 1000);
}

async function doStart() {
  $("previewPanel").classList.add("hidden");
  state.running = true;
  state.jobStart = performance.now();
  state.speedSamples = [];
  $("progressTitle").textContent =
    state.plan.mode === "move" ? t("progressMove") : t("progressCopy");
  $("cancelBtn").disabled = false;
  $("cancelBtn").textContent = t("cancelJob");
  $("overallBar").style.width = "0%";
  $("fileBar").style.width = "0%";
  $("overallPct").textContent = "0.0%";
  $("filePct").textContent = "";
  $("currentPath").textContent = "";
  $("statFiles").textContent = `0 / ${state.plan.total_files ?? ""}`;
  $("progressPanel").classList.remove("hidden");
  applyI18n();
  try {
    const outcome = await call("start_cmd", {
      resolutions: collectResolutions(),
      verifyCopy: $("verifyOn").checked,
    });
    state.outcome = outcome;
    showResult(outcome);
    toast(outcome.cancelled ? t("resultCancelled") : t("resultDone"));
  } catch (e) {
    warn(String(e));
    toast(`${t("failed")}: ${e}`);
  } finally {
    state.running = false;
    $("progressPanel").classList.add("hidden");
    applyI18n();
  }
}

function showResult(outcome) {
  $("resultTitle").textContent = outcome.cancelled ? t("resultCancelled") : t("resultDone");
  $("resultSummary").textContent = t("resultSummary", {
    copied: outcome.copied, renamed: outcome.renamed,
    skipped: outcome.skipped, failed: outcome.failed,
    bytes: fmtBytes(outcome.bytes_copied),
    time: fmtTime(outcome.elapsed_ms / 1000),
  });
  const list = $("resultList");
  list.innerHTML = "";
  for (const r of outcome.results.slice(0, RENDER_CAP)) {
    const row = document.createElement("div");
    row.className = "preview-row";
    const bad = r.status === "failed" || r.status === "cancelled";
    row.innerHTML = `<span class="icon">${kindIcon(r.kind)}</span>
      <span class="paths"><div class="src" title="${esc(r.src)}">${esc(r.src)}</div>
      <div class="dst" title="${esc(r.dest)}">→ ${esc(r.dest)}${r.message ? ` · ${esc(r.message)}` : ""}</div></span>
      <span class="size">${r.bytes ? fmtBytes(r.bytes) : ""}</span>
      <span class="status-tag${bad ? " bad" : ""}">${esc(r.status)}${r.verified ? " ✓" : ""}</span>`;
    list.appendChild(row);
  }
  if (outcome.results.length > RENDER_CAP) {
    const more = document.createElement("div");
    more.className = "list-note";
    more.textContent = t("moreRows", outcome.results.length - RENDER_CAP);
    list.appendChild(more);
  }
  const delBtn = $("deleteOriginalsBtn");
  const n = outcome.delete_candidates?.length || 0;
  delBtn.classList.toggle("hidden", n === 0);
  if (n) delBtn.textContent = t("deleteBtn", n);
  $("resultPanel").classList.remove("hidden");
}

// ------------------------------------------------------------- delete step
function showDeletePreview() {
  const outcome = state.outcome;
  if (!outcome) return;
  $("deleteSummary").textContent =
    t("deleteSummary", outcome.delete_candidates.length, outcome.source_dirs.length);
  const list = $("deleteList");
  list.innerHTML = "";
  for (const cand of outcome.delete_candidates.slice(0, RENDER_CAP)) {
    const row = document.createElement("div");
    row.className = "preview-row";
    row.innerHTML = `<span class="icon">${kindIcon(cand.kind)}</span>
      <span class="paths"><div class="src" title="${esc(cand.src)}">${esc(cand.src)}</div>
      <div class="dst" title="${esc(cand.dest)}">✓ ${esc(cand.dest)}</div></span>
      <span class="size">${cand.size ? fmtBytes(cand.size) : ""}</span>`;
    list.appendChild(row);
  }
  if (outcome.delete_candidates.length > RENDER_CAP) {
    const more = document.createElement("div");
    more.className = "list-note";
    more.textContent = t("moreRows", outcome.delete_candidates.length - RENDER_CAP);
    list.appendChild(more);
  }
  $("resultPanel").classList.add("hidden");
  $("deletePanel").classList.remove("hidden");
}

async function doDeleteOriginals() {
  $("deletePanel").classList.add("hidden");
  const cands = state.outcome?.delete_candidates || [];
  progShow(t("deleting"), cands[0]?.src || "", cands.length);
  try {
    const res = await call("delete_originals_cmd");
    let msg = t("deletedResult", res.deleted, res.dirs_removed, res.dirs_kept);
    if (res.problems?.length) msg += "\n" + res.problems.join("\n");
    resultNote(msg);
    toast(msg.split("\n")[0]);
    if (state.outcome) state.outcome.delete_candidates = [];
  } catch (e) {
    warn(String(e));
    toast(`${t("failed")}: ${e}`);
  } finally { progHide(); }
}

// ------------------------------------------------------------- wiring
function closeMenus() {
  document.querySelectorAll(".menu-list").forEach((m) => m.classList.add("hidden"));
}

async function pickFiles() {
  try {
    const picked = await call("pick_files_cmd", { current: $("destPath").value });
    if (picked?.length) addSources(picked);
  } catch (e) { warn(String(e)); }
}
async function pickFolderAsSource() {
  try {
    const picked = await call("pick_folder_cmd", { current: $("destPath").value });
    if (picked) addSources([picked]);
  } catch (e) { warn(String(e)); }
}
async function pickDest() {
  try {
    const picked = await call("pick_folder_cmd", { current: $("destPath").value });
    if (picked) {
      $("destPath").value = picked;
      saveSettings({ last_dest: picked });
    }
  } catch (e) { warn(String(e)); }
}
async function openDest() {
  const dest = $("destPath").value.trim();
  if (!dest) { warn(t("needDest")); return; }
  try { await call("open_path", { path: dest }); } catch (e) { warn(String(e)); }
}

function wire() {
  document.querySelectorAll(".menu-btn").forEach((btn) => {
    btn.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const list = $(`menu-${btn.dataset.menu}`);
      const wasHidden = list.classList.contains("hidden");
      closeMenus();
      if (wasHidden) list.classList.remove("hidden");
    });
  });
  document.addEventListener("click", closeMenus);
  document.querySelectorAll(".menu-list button").forEach((b) =>
    b.addEventListener("click", closeMenus));

  $("mAddFiles").onclick = pickFiles;
  $("addFilesBtn").onclick = pickFiles;
  $("mAddFolder").onclick = pickFolderAsSource;
  $("addFolderBtn").onclick = pickFolderAsSource;
  $("mPickDest").onclick = pickDest;
  $("pickDestBtn").onclick = pickDest;
  $("mOpenDest").onclick = openDest;
  $("openDestBtn").onclick = openDest;
  $("openDestResultBtn").onclick = openDest;
  $("mQuit").onclick = () => call("quit_app");
  $("mSelectAll").onclick = () => {
    state.selected = new Set(state.sources.keys());
    renderSources();
  };
  const removeSelected = () => {
    state.sources = state.sources.filter((_, i) => !state.selected.has(i));
    state.selected.clear();
    renderSources();
  };
  $("mRemoveSelected").onclick = removeSelected;
  $("removeSelectedBtn").onclick = removeSelected;
  const clearSources = () => {
    state.sources = [];
    state.selected.clear();
    renderSources();
  };
  $("mClearSources").onclick = clearSources;
  $("clearSourcesBtn").onclick = clearSources;

  $("modeCopy").onclick = () => saveSettings({ mode: "copy" });
  $("modeMove").onclick = () => saveSettings({ mode: "move" });
  $("verifyOn").onchange = (ev) => saveSettings({ verify_copy: ev.target.checked });
  $("search").addEventListener("input", renderSources);
  $("previewBtn").onclick = doPreview;
  $("previewCancel").onclick = () => $("previewPanel").classList.add("hidden");
  $("previewConfirm").onclick = doStart;
  document.querySelectorAll("[data-apply]").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll(".resolution").forEach((sel) => {
        sel.value = btn.dataset.apply;
      });
    };
  });
  $("cancelBtn").onclick = async () => {
    $("cancelBtn").disabled = true;
    $("cancelBtn").textContent = t("cancelling");
    try { await call("cancel_cmd"); } catch (e) { /* demo */ }
  };
  $("resultClose").onclick = () => $("resultPanel").classList.add("hidden");
  $("deleteOriginalsBtn").onclick = showDeletePreview;
  $("deleteCancel").onclick = () => {
    $("deletePanel").classList.add("hidden");
    resultNote(t("keptOriginals"));
  };
  $("deleteConfirm").onclick = doDeleteOriginals;

  const themeSel = $("setTheme");
  themeSel.innerHTML = THEMES.map((name) =>
    `<option value="${name}">${name}</option>`).join("");
  $("mSettings").onclick = () => {
    themeSel.value = state.settings.theme;
    $("setLang").value = state.settings.language;
    $("dataPath").textContent = state.dataPath;
    $("settingsPanel").classList.remove("hidden");
  };
  $("settingsClose").onclick = () => {
    $("settingsPanel").classList.add("hidden");
    saveSettings({ theme: themeSel.value, language: $("setLang").value });
  };
  $("mAbout").onclick = () => $("aboutPanel").classList.remove("hidden");
  $("aboutClose").onclick = () => $("aboutPanel").classList.add("hidden");
}

async function init() {
  wire();
  try {
    const view = await call("get_state");
    if (view?.settings) state.settings = view.settings;
    state.dataPath = view?.data_path || "";
    lang = state.settings.language;
    document.documentElement.dataset.theme = state.settings.theme;
    if (state.settings.last_dest) $("destPath").value = state.settings.last_dest;
    if (view?.initial_paths?.length) addSources(view.initial_paths);
  } catch (e) { /* defaults */ }
  if (DEMO) {
    state.sources = ["/home/user/Photos", "/home/user/report.pdf"];
    $("destPath").value = "/media/backup";
    resultNote(t("demoNote"));
  }
  syncModeUi();
  applyI18n();

  if (listen) {
    await listen("copy-progress", (event) => onProgress(event.payload));
    await listen("tauri://drag-enter", () => document.body.classList.add("dragging"));
    await listen("tauri://drag-leave", () => document.body.classList.remove("dragging"));
    await listen("tauri://drag-drop", (event) => {
      document.body.classList.remove("dragging");
      addSources(event.payload?.paths || []);
    });
  }
}

init();
