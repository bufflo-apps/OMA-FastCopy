use omafastcopy_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

fn tmpdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omafastcopy-test-{}-{}",
        std::process::id(),
        name
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn run(plan: &Plan, resolutions: Vec<Resolution>) -> Outcome {
    let cancel = AtomicBool::new(false);
    execute(plan, &resolutions, false, &cancel, &mut |_| {})
}

#[test]
fn copy_tree_with_empty_dir_and_progress() {
    let base = tmpdir("copy-tree");
    let src = base.join("src");
    write(&src.join("a.txt"), b"hello");
    write(&src.join("sub/b.bin"), &vec![7u8; 100_000]);
    fs::create_dir_all(src.join("empty")).unwrap();
    let dest = base.join("dest");
    fs::create_dir_all(&dest).unwrap();

    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    assert_eq!(plan.total_files, 2);
    assert_eq!(plan.total_bytes, 100_005);
    assert_eq!(plan.conflict_count, 0);

    let cancel = AtomicBool::new(false);
    let mut last_total = 0u64;
    let outcome = execute(&plan, &[], false, &cancel, &mut |p| {
        last_total = p.total_bytes_done;
    });
    assert_eq!(outcome.copied, 2);
    assert_eq!(outcome.failed, 0);
    assert_eq!(last_total, 100_005);
    assert_eq!(fs::read(dest.join("src/a.txt")).unwrap(), b"hello");
    assert_eq!(fs::read(dest.join("src/sub/b.bin")).unwrap().len(), 100_000);
    assert!(dest.join("src/empty").is_dir());
    // Copy mode never offers originals for deletion.
    assert!(outcome.delete_candidates.is_empty());
}

#[test]
fn conflict_defaults_to_skip_and_overwrite_is_explicit() {
    let base = tmpdir("conflict");
    let src = base.join("f.txt");
    write(&src, b"new content");
    let dest = base.join("dest");
    write(&dest.join("f.txt"), b"old");

    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    assert_eq!(plan.conflict_count, 1);
    assert_eq!(plan.entries[0].conflict.as_deref(), Some("exists"));

    // No resolution passed -> skipped, destination untouched.
    let outcome = run(&plan, vec![]);
    assert_eq!(outcome.skipped, 1);
    assert_eq!(fs::read(dest.join("f.txt")).unwrap(), b"old");

    // Explicit overwrite replaces it.
    let outcome = run(
        &plan,
        vec![Resolution { index: 0, action: "overwrite".into() }],
    );
    assert_eq!(outcome.copied, 1);
    assert_eq!(fs::read(dest.join("f.txt")).unwrap(), b"new content");
}

#[test]
fn rename_resolution_keeps_both() {
    let base = tmpdir("rename");
    let src = base.join("photo.jpg");
    write(&src, b"new");
    let dest = base.join("dest");
    write(&dest.join("photo.jpg"), b"old");
    write(&dest.join("photo (1).jpg"), b"older");

    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    let outcome = run(
        &plan,
        vec![Resolution { index: 0, action: "rename".into() }],
    );
    assert_eq!(outcome.renamed, 1);
    assert_eq!(fs::read(dest.join("photo.jpg")).unwrap(), b"old");
    assert_eq!(fs::read(dest.join("photo (2).jpg")).unwrap(), b"new");
}

#[test]
fn destination_inside_source_is_refused() {
    let base = tmpdir("inside");
    let src = base.join("src");
    write(&src.join("a.txt"), b"x");
    let inside = src.join("backup");
    let err = plan_copy(
        &[src.display().to_string()],
        &inside.display().to_string(),
        "copy",
    )
    .unwrap_err();
    assert!(err.contains("inside source folder"), "{err}");
}

#[test]
fn same_file_is_always_skipped() {
    let base = tmpdir("same");
    let src = base.join("f.txt");
    write(&src, b"data");
    // Destination folder is the file's own folder -> dest == src.
    let plan = plan_copy(&[src.display().to_string()], &base.display().to_string(), "copy")
        .unwrap();
    assert_eq!(plan.entries[0].conflict.as_deref(), Some("same_file"));
    let outcome = run(
        &plan,
        vec![Resolution { index: 0, action: "overwrite".into() }],
    );
    assert_eq!(outcome.skipped, 1);
    assert_eq!(fs::read(&src).unwrap(), b"data");
}

#[test]
fn duplicate_destinations_are_flagged() {
    let base = tmpdir("dup");
    write(&base.join("one/f.txt"), b"1");
    write(&base.join("two/f.txt"), b"2");
    let dest = base.join("dest");
    fs::create_dir_all(&dest).unwrap();
    let plan = plan_copy(
        &[
            base.join("one/f.txt").display().to_string(),
            base.join("two/f.txt").display().to_string(),
        ],
        &dest.display().to_string(),
        "copy",
    )
    .unwrap();
    assert_eq!(plan.entries[1].conflict.as_deref(), Some("duplicate"));
    let outcome = run(
        &plan,
        vec![Resolution { index: 1, action: "rename".into() }],
    );
    assert_eq!(outcome.copied, 1);
    assert_eq!(outcome.renamed, 1);
    assert_eq!(fs::read(dest.join("f.txt")).unwrap(), b"1");
    assert_eq!(fs::read(dest.join("f (1).txt")).unwrap(), b"2");
}

#[test]
fn move_verifies_then_delete_originals_keeps_skipped() {
    let base = tmpdir("move");
    let src = base.join("src");
    write(&src.join("keep.txt"), b"move me");
    write(&src.join("clash.txt"), b"new clash");
    let dest = base.join("dest");
    write(&dest.join("src/clash.txt"), b"old clash");

    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "move")
        .unwrap();
    // clash.txt conflicts; default skip.
    let outcome = run(&plan, vec![]);
    assert_eq!(outcome.copied, 1);
    assert_eq!(outcome.skipped, 1);
    // Only the verified copy is a delete candidate.
    assert_eq!(outcome.delete_candidates.len(), 1);
    assert!(outcome.delete_candidates[0].src.ends_with("keep.txt"));
    assert!(outcome.results.iter().any(|r| r.verified));

    let deleted = delete_originals(&outcome.delete_candidates, &outcome.source_dirs);
    assert_eq!(deleted.deleted, 1);
    assert!(!src.join("keep.txt").exists());
    // Skipped original stays, so the source folder is kept too.
    assert!(src.join("clash.txt").exists());
    assert!(src.is_dir());
    assert_eq!(fs::read(dest.join("src/keep.txt")).unwrap(), b"move me");
}

#[test]
fn delete_originals_rechecks_destination() {
    let base = tmpdir("delete-recheck");
    let src = base.join("src");
    write(&src.join("a.txt"), b"12345");
    let dest = base.join("dest");
    fs::create_dir_all(&dest).unwrap();
    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "move")
        .unwrap();
    let outcome = run(&plan, vec![]);
    assert_eq!(outcome.delete_candidates.len(), 1);
    // Destination vanishes before the user confirms deletion.
    fs::remove_file(dest.join("src/a.txt")).unwrap();
    let deleted = delete_originals(&outcome.delete_candidates, &outcome.source_dirs);
    assert_eq!(deleted.deleted, 0);
    assert_eq!(deleted.problems.len(), 1);
    assert!(src.join("a.txt").exists());
}

#[test]
fn cancel_before_start_copies_nothing_and_leaves_no_temp() {
    let base = tmpdir("cancel");
    let src = base.join("big.bin");
    write(&src, &vec![3u8; 2_000_000]);
    let dest = base.join("dest");
    write(&dest.join("big.bin"), b"original destination");
    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    let cancel = AtomicBool::new(true);
    let outcome = execute(
        &plan,
        &[Resolution { index: 0, action: "overwrite".into() }],
        false,
        &cancel,
        &mut |_| {},
    );
    assert!(outcome.cancelled);
    assert_eq!(fs::read(dest.join("big.bin")).unwrap(), b"original destination");
    let leftovers: Vec<_> = fs::read_dir(&dest)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains("omafastcopy-part"))
        .collect();
    assert!(leftovers.is_empty());
}

#[test]
fn symlink_copied_as_link_not_followed() {
    let base = tmpdir("link");
    write(&base.join("real.txt"), b"real");
    std::os::unix::fs::symlink("real.txt", base.join("link.txt")).unwrap();
    let dest = base.join("dest");
    fs::create_dir_all(&dest).unwrap();
    let plan = plan_copy(
        &[base.join("link.txt").display().to_string()],
        &dest.display().to_string(),
        "copy",
    )
    .unwrap();
    assert_eq!(plan.entries[0].kind, EntryKind::Symlink);
    let outcome = run(&plan, vec![]);
    assert_eq!(outcome.copied, 1);
    assert_eq!(
        fs::read_link(dest.join("link.txt")).unwrap().display().to_string(),
        "real.txt"
    );
}

#[test]
fn permissions_and_mtime_preserved() {
    use std::os::unix::fs::PermissionsExt;
    let base = tmpdir("stamp");
    let src = base.join("run.sh");
    write(&src, b"#!/bin/sh\n");
    fs::set_permissions(&src, fs::Permissions::from_mode(0o751)).unwrap();
    let dest = base.join("dest");
    fs::create_dir_all(&dest).unwrap();
    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    run(&plan, vec![]);
    let meta = fs::metadata(dest.join("run.sh")).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o751);
    let src_mtime = fs::metadata(&src).unwrap().modified().unwrap();
    assert_eq!(meta.modified().unwrap(), src_mtime);
}

#[test]
fn missing_destination_folder_is_created_after_preview() {
    let base = tmpdir("create-dest");
    let src = base.join("a.txt");
    write(&src, b"hi");
    let dest = base.join("new/nested");
    let plan = plan_copy(&[src.display().to_string()], &dest.display().to_string(), "copy")
        .unwrap();
    assert!(plan.dest_will_create);
    assert!(!dest.exists(), "planning must not create anything");
    let outcome = run(&plan, vec![]);
    assert_eq!(outcome.copied, 1);
    assert_eq!(fs::read(dest.join("a.txt")).unwrap(), b"hi");
}

#[test]
fn settings_normalize_and_roundtrip() {
    let base = tmpdir("settings");
    let mut store = Store::default();
    store.settings.theme = "nope".into();
    store.settings.language = "fr".into();
    store.settings.mode = "teleport".into();
    store.settings.normalize();
    assert_eq!(store.settings.theme, "caramel");
    assert_eq!(store.settings.language, "en");
    assert_eq!(store.settings.mode, "copy");
    store.settings.language = "ko".into();
    save_store(&base, &store).unwrap();
    let loaded = load_store(&base);
    assert_eq!(loaded.settings.language, "ko");
}
