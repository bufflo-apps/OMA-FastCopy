# OMA-FastCopy

Fast file copy and move for Linux, in the spirit of FastCopy — core
features only, preview first, nothing runs on its own.

## What it does

- **Copy / Move** files and folders (subfolders included, empty folders
  kept, links copied as links, permissions and timestamps preserved).
- **Sources**: Add files / Add folder buttons, drag & drop onto the
  window, or "Open With" from the file manager (pre-fills the list
  only — nothing starts by itself).
- **Destination**: type the path or browse. A missing destination
  folder is created only after you confirm the preview.
- **Preview before anything is written**: every file with its size,
  total size, and every conflict. Each conflict defaults to **Skip**;
  choose **Overwrite** or **Rename** (`name (1).ext`) per file or for
  all conflicts at once.
- **Progress**: overall and current-file bars, files done/total, bytes,
  live speed, time remaining and elapsed time. **Cancel** is always
  available; overwriting copies to a temp file first, so cancelling
  never leaves a half-written destination file.
- **Move is copy + verify + ask**: every copied file is read back and
  checked (size + content hash). Only verified originals are then
  listed in a separate "Delete originals?" preview, and deletion
  happens only when you confirm that exact list. Skipped or failed
  items are never deleted, and source folders are removed only if
  they end up empty.
- **Result list**: per-file copied / renamed / skipped / failed with
  sizes and reasons.
- Safety refusals: copying a folder into itself, and copying a file
  onto itself. Overwriting a whole destination folder with a file is
  refused (rename or skip instead).
- 10 themes (caramel default), English default / Korean in Settings,
  version shown in the footer.

Not in v1: job queue, sync/differential mode, scheduling, network
paths beyond what your filesystem already mounts.

## Build & install

Xubuntu 24.04 (KDE, X11) first; Arch Linux also supported by the
scripts.

```bash
./build-appimage.sh --install-deps --install
```

- Build only: `./build-appimage.sh`
- Install a built AppImage: `./install-appimage.sh`
  (installs to `~/.local/opt/omafastcopy/`, command `omafastcopy`,
  app-menu entry; folder "Open With" is registered but the default
  file manager is not changed)
- Uninstall: `./install-appimage.sh --uninstall`
  (settings in `~/.config/omafastcopy/` are kept)

Optional: `kdialog` (KDE) or `zenity` for the file/folder pickers.
Without them you can still type paths and drag & drop.

## How to use

1. Add source files/folders (buttons or drag & drop).
2. Pick Copy or Move, choose the destination folder.
3. **Preview…** — check the list, set each conflict to Skip /
   Overwrite / Rename, then **Copy now** / **Move now**.
4. Watch progress; Cancel any time.
5. Move only: after the result, **Delete verified originals…** shows
   the exact list again — confirm there, or keep the originals.

---

# OMA-FastCopy (한국어)

FastCopy 방식의 리눅스 파일 복사·이동 프로그램입니다. 핵심 기능만,
미리보기 먼저, 자동으로 실행되는 것은 없습니다.

## 기능

- 파일·폴더 **복사/이동** (하위 폴더 포함, 빈 폴더 유지, 링크는
  링크로 복사, 권한·시간 정보 유지)
- **출발**: 파일 추가/폴더 추가 버튼, 창에 끌어다 놓기, 파일
  관리자 "다른 프로그램으로 열기"(목록만 채우고 자동 실행 없음)
- **도착**: 경로 직접 입력 또는 찾아보기. 없는 도착 폴더는
  미리보기 확인 후에만 만듭니다.
- **쓰기 전 미리보기**: 모든 파일과 크기, 전체 용량, 충돌 목록.
  충돌 기본값은 **건너뛰기**이며 파일별 또는 전체로
  **덮어쓰기**/**이름변경**(`이름 (1).확장자`)을 고를 수 있습니다.
- **진행 표시**: 전체·현재 파일 진행률, 파일 수, 용량, 실시간
  속도, 남은 시간, 걸린 시간. **취소**는 언제든 가능하고,
  덮어쓰기는 임시 파일에 먼저 복사하므로 취소해도 반쪽 파일이
  남지 않습니다.
- **이동은 복사+검증+확인**: 복사본을 다시 읽어 크기+내용을
  검증하고, 검증된 원본만 따로 "원본 삭제?" 미리보기에 올려
  그 목록을 확인할 때만 삭제합니다. 건너뛴/실패한 항목은
  삭제되지 않고, 출발 폴더는 비었을 때만 지웁니다.
- **결과 목록**: 파일별 복사/이름변경/건너뜀/실패와 크기, 이유.
- 안전 거부: 폴더를 자기 안에 복사, 파일을 자기 자신에 복사.
  도착 폴더 전체를 파일로 덮어쓰는 것도 거부합니다.
- 테마 10종(카라멜 기본), 영어 기본/설정에서 한국어, 하단 버전 표시.

v1에 없음: 작업 큐, 동기화/차분 모드, 예약, 마운트되지 않은
네트워크 경로.

## 빌드·설치

Xubuntu 24.04(KDE, X11) 우선, Arch Linux도 스크립트 지원.

```bash
./build-appimage.sh --install-deps --install
```

- 빌드만: `./build-appimage.sh`
- 설치: `./install-appimage.sh` (`~/.local/opt/omafastcopy/`,
  명령 `omafastcopy`, 앱 메뉴 등록. 폴더 "다른 프로그램으로
  열기"만 등록하고 기본 파일 관리자는 바꾸지 않음)
- 제거: `./install-appimage.sh --uninstall`
  (설정 `~/.config/omafastcopy/`는 유지)

선택: 파일 선택창용 `kdialog`(KDE) 또는 `zenity`. 없어도 경로
입력·끌어다 놓기는 됩니다.

## 사용법

1. 출발 파일·폴더 추가 (버튼 또는 끌어다 놓기)
2. 복사/이동 선택, 도착 폴더 지정
3. **미리보기…** — 목록 확인, 충돌마다 건너뛰기/덮어쓰기/
   이름변경 선택 후 **지금 복사**/**지금 이동**
4. 진행률 확인, 필요하면 취소
5. 이동만: 결과 뒤 **검증된 원본 삭제…**에서 목록을 다시
   확인하고 삭제하거나 원본 유지

## v2 (2026-12-23)

Progress status window for long work (task name, current item, real % with bar and done/total where known, indeterminate bar where not — never a fake %), plus completion and failure notifications. Existing preview/confirm flows, design, menus and features unchanged; nothing runs automatically. Previous version v1 should not be built.
