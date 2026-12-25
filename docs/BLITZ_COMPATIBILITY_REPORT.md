# Blitz Native Compatibility Report (`BlitzPlay`)

This document catalogs every **Blitz-specific CSS, layout, hit-testing, and interaction limitation** encountered while running `BlitzPlay` natively on Windows via `dioxus-native` (Blitz) compared against Chromium (Web) and WebView2 (Desktop), along with minimal reproductions and the workarounds applied in this repository.

## Environment

| Component | Version / Revision |
| :--- | :--- |
| **Dioxus** | `0.8.0-alpha.4` (`dioxus-native`) |
| **Blitz** | `0.3.0-beta.8` (Dioxus patch rev `02cf246ddfd87a21075d252d65e831cc83dc80dd`) |
| **OS Tested** | Windows 11 (frameless window via `with_decorations(false)`) |
| **Reference Engines** | Chromium 135 (Web WASM) & WebView2 (Desktop) — all 8 issues do **not** occur on Chromium/WebView2 |

---

## Summary of Blitz Limitations & Workarounds

| # | Category | Issue in Blitz | Workaround in `BlitzPlay` |
| :- | :--- | :--- | :--- |
| 1 | **Layout / UA Stylesheet** | `<button>` defaults to `content-box`, causing `width: 100%` + padding or fixed `height` + padding to overflow parent borders | Added global `.vlc-root, .vlc-root *, ... { box-sizing: border-box; }` in `assets/blitz-compat.css` |
| 2 | **Hit-Testing / Stacking** | Child `position: fixed` menu nested inside a `position: fixed` clickaway backdrop has clicks swallowed by the parent backdrop | Split clickaway backdrop (`z-index: 85`) and menu (`z-index: 86`) into sibling elements in `cone_menu.rs` & `context_menu.rs` |
| 3 | **HTML Form Controls** | `<input type="range">` overlay (`opacity: 0`) does not emit `oninput` on mouse click/drag | Added `onmousedown`/`onmousemove` pointer scrubbing on host containers + `pointer-events: none` on the range input under `cfg!(feature = "native")` in `player_bar.rs` |
| 4 | **Taffy Grid + Flex Button** | `<button>` with `display: flex; flex-direction: column` inside a CSS Grid collapses to ~1px height when child thumbnail uses `aspect-ratio` without `min-height` | Added explicit `min-height: 206px` on `.vlc-resume-card` and `flex-shrink: 0; min-height: 124px` on `.vlc-resume-thumb` in `assets/blitz-compat.css` |
| 5 | **HTML5 Drag-and-Drop** | `draggable="true"` / `ondragstart` / `ondrop` events are not yet dispatched in Blitz | Added accessible Move Up (`↑`) / Move Down (`↓`) buttons on queue rows in `queue_drawer.rs` |
| 6 | **Hit-Testing Transparent Nodes** | `position: fixed` edge/corner resize handles with `background: transparent` are skipped during pointer hit-testing in Blitz | Set `background: rgba(0, 0, 0, 0.001)` and enlarged edge strips to `7px` / corners to `14px` in `assets/blitz-compat.css` (and mounted `WindowResizeHandles` globally in `src/main.rs`) |
| 7 | **HTML File Input Crash** | Clicking `<input type="file" accept="video/*,audio/*,...">` inside `<label>` crashes the Blitz native process on Windows | Bypassed `<input type="file">` under `cfg(feature = "native")` and invoked `rfd::AsyncFileDialog` off-thread in `topbar.rs` & `subtitles_panel.rs` |
| 8 | **OS File Drag-and-Drop** | OS-to-window file drops do not trigger DOM `ondragover` / `ondrop` events in Blitz | Added an explicit "Browse Files" button using `rfd::AsyncFileDialog` inside the Home Hub dropzone card (`home_hub.rs`) |

---

## Detailed Findings (Ready for `DioxusLabs/blitz` Issues)

### 1. `<button>` Defaults to `box-sizing: content-box` (Unlike Browser UA Stylesheets)

* **Observed Symptom:**
  * Topbar search button (`.vlc-search-pill`, `height: 32px; padding: 6px 12px;`) expands to `44px` total height and touches the top/bottom borders of the `46px` titlebar.
  * Settings sidebar nav buttons (`.vlc-set-nav-item`, `width: 100%; padding: 8px 12px;`) extend `24px` past the right border of the sidebar container.
  * Cone Menu rows (`.vlc-menu-row`, `width: 100%; padding: 8px 12px;`) push right-aligned keyboard shortcuts (`Ctrl+O`, `Space`, `Ctrl+P`) outside the popup border.
* **Root Cause:** Standard browser UA stylesheets apply `box-sizing: border-box` to `<button>` elements. Blitz's UA stylesheet leaves `<button>` as `content-box`, so `width: 100%` + horizontal padding overflows any container unless a global `box-sizing: border-box` reset is present.
* **Minimal Repro:**
  ```html
  <div style="width: 240px; border: 1px solid #444; padding: 8px;">
    <button style="width: 100%; padding: 8px 14px; display: flex; justify-content: space-between;">
      <span>Open File</span><span>Ctrl+O</span>
    </button>
  </div>
  ```
* **Workaround (`assets/blitz-compat.css`):** Global `.vlc-root, .vlc-root *, .vlc-root *::before, .vlc-root *::after { box-sizing: border-box; }` plus `min-width: 0` on flex children and explicit `width: 280px; overflow: hidden;` on `.vlc-cone-menu` / `.vlc-context-menu`.
* **Suggested Upstream Fix:** Add `box-sizing: border-box;` to `button`, `input`, and `select` in Blitz's default UA stylesheet (`blitz-dom` / `ua.css`).

---

### 2. Nested `position: fixed` Menu Inside a `position: fixed` Backdrop Swallows Clicks

* **Observed Symptom:** Opening the Cone Menu (`.vlc-cone-menu`) or Context Menu (`.vlc-context-menu`) renders the menu visually on top of the backdrop, but clicking any menu item triggers the outer `.vlc-menu-clickaway` `onclick` handler (closing the menu without executing the item's `onclick`).
* **Root Cause:** When a `position: fixed` element without an explicit `z-index` is nested inside a `position: fixed; inset: 0; z-index: 85;` parent, Blitz's hit-tester resolves the pointer hit to the outer backdrop instead of the nested fixed menu child.
* **Minimal Repro:**
  ```rust
  div {
      style: "position: fixed; inset: 0; z-index: 85;",
      onclick: move |_| open.set(false),
      div {
          style: "position: fixed; top: 48px; left: 10px;",
          onclick: move |evt| evt.stop_propagation(),
          button { onclick: move |_| do_action(), "Click me" }
      }
  }
  ```
* **Workaround (`src/components/cone_menu.rs`, `src/components/context_menu.rs`, `assets/blitz-compat.css`):** Render `.vlc-menu-clickaway` (`z-index: 85`) and `.vlc-cone-menu` / `.vlc-context-menu` (`z-index: 86`) as **sibling** elements rather than parent/child.
* **Suggested Upstream Fix:** Ensure hit-testing traverses descendants in reverse paint order (topmost painted box first) even when both ancestor and descendant are `position: fixed`.

---

### 3. `<input type="range">` Overlays (`opacity: 0`) Do Not Fire `oninput` on Pointer Click/Drag

* **Observed Symptom:** Both the bottom seek bar (`.vlc-jux-seek-bar`) and cone volume slider (`.vlc-cone-vol-slider-box`) use a visually styled track/SVG with a transparent `<input type="range" class="vlc-range-overlay">` overlaid on top (`opacity: 0`). In Chromium/WebView2 this provides native scrubbing + keyboard accessibility; in Blitz, clicking or dragging the range input does nothing.
* **Root Cause:** Blitz does not currently implement interactive pointer scrubbing/value updates for `<input type="range">`, and the overlaid `<input>` intercepts mouse events before they reach the container.
* **Workaround (`src/components/player_bar.rs`, `assets/blitz-compat.css`):**
  * Added `onmousedown`, `onmousemove`, `onmouseup`, and `onmouseleave` pointer scrubbing directly on `.vlc-jux-seek-bar` (measuring width via `onmounted` + `get_client_rect()`) and `.vlc-cone-vol-slider-box` (`88px` fixed width).
  * Applied `.vlc-range-overlay-native-passthrough { pointer-events: none; }` when `cfg!(feature = "native")` so pointer events reach the container on Blitz while keeping native `<input type="range">` intact on Web/Desktop.
* **Suggested Upstream Fix:** Implement pointer click/drag value calculation and `oninput` dispatch for `<input type="range">` in `blitz-dom`.

---

### 4. CSS Grid + Flex-Column `<button>` Collapses to 1px Height with `aspect-ratio` Child

* **Observed Symptom:** In the Home Hub's "Continue Watching" section (`.vlc-resume-grid`), all 5 video cards collapsed vertically into thin 1px horizontal lines in Blitz, while the "Listen Again" cards immediately below rendered normally.
* **Root Cause:** Each `.vlc-resume-card` is a `<button>` with `display: flex; flex-direction: column;` inside a CSS Grid (`grid-template-columns: repeat(auto-fill, minmax(210px, 1fr))`), whose top child (`.vlc-resume-thumb`) relied on `aspect-ratio: 16 / 9` without an explicit `min-height`. In Blitz/Taffy, intrinsic height resolution for `<button>` flex-columns with `aspect-ratio` children inside CSS Grid can collapse to `0px`.
* **Workaround (`assets/blitz-compat.css`):** Added `min-height: 206px; width: 100%;` on `.vlc-resume-card` and `flex-shrink: 0; min-height: 124px; width: 100%;` on `.vlc-resume-thumb`.
* **Suggested Upstream Fix:** Verify Taffy's definite/indefinite cross-size pass for `aspect-ratio` children inside flex-column `<button>` grid items.

---

### 5. HTML5 Drag-and-Drop (`draggable`, `ondragstart`, `ondrop`) Unsupported

* **Observed Symptom:** Queue items inside `DragAndDropList` (`src/components/queue_drawer.rs`) cannot be reordered via mouse drag on Blitz native.
* **Root Cause:** HTML5 Drag-and-Drop events (`dragstart`, `dragover`, `drop`) are not yet implemented in Blitz/Winit.
* **Workaround (`src/components/queue_drawer.rs`, `assets/blitz-compat.css`):** Added compact, keyboard-accessible Move Up (`ChevronUp`) and Move Down (`ChevronDown`) buttons to each queue row that swap items in `state.library` and keep `state.active_index` synchronized.
* **Suggested Upstream Fix:** Implement HTML5 DnD event dispatch (or pointer-event capture API `setPointerCapture`) in Blitz.

---

### 6. `position: fixed` Resize Handles with `background: transparent` Skipped by Hit-Tester

* **Observed Symptom:** On a frameless window (`with_decorations(false)`), the 8 edge/corner resize strips (`.vlc-resize-n/s/e/w/nw/ne/sw/se`) calling `window.drag_resize_window(ResizeDirection::...)` never received `onmousedown` or cursor hover changes in Blitz, making the window impossible to resize from its edges.
* **Root Cause:** Blitz's hit-testing skips `position: fixed` elements whose computed background is fully transparent (`rgba(0, 0, 0, 0)`) and has no text/border content. (Separately, in `BlitzPlay`, `WindowResizeHandles` was also only mounted in `mini_player` mode and is now mounted globally in `src/main.rs`.)
* **Workaround (`src/main.rs`, `src/components/sidebar.rs`, `assets/blitz-compat.css`):**
  * Mounted `WindowResizeHandles {}` globally across all window modes in `src/main.rs`.
  * Changed `.vlc-resize-handle` to `background: rgba(0, 0, 0, 0.001);` (imperceptible visually, but registered as hit-testable by Blitz) and widened edge hit strips from `5px` → `7px` and corners from `10px` → `14px`.
  * Added a subtle `1px solid rgba(255, 255, 255, 0.08)` outer border on `.vlc-root` so frameless window boundaries are clearly visible against dark desktops.
  * Added `onmousedown` window-drag (`drag_window()`) on empty `<aside class="vlc-sidebar">` space (in addition to the topbar) for ergonomic window movement.
* **Suggested Upstream Fix:** Include `pointer-events: auto` elements with `background: transparent` in Blitz's hit-test pass regardless of paint opacity, matching CSS Pointer Events / W3C hit-testing behavior.

---

### 7. `<input type="file">` Crashes Blitz Native on Windows

* **Observed Symptom:** Clicking the topbar "Open" control (`<label><input type="file" multiple accept="video/*,audio/*,.mkv,..."></label>`) immediately crashes the Blitz native executable on Windows.
* **Root Cause:** Blitz's built-in file input handler invokes a blocking native dialog or fails when parsing MIME wildcard filters (`video/*`, `audio/*`) / dispatching `FormEvent::files()` on the Winit main loop.
* **Workaround (`src/components/topbar.rs`, `src/components/subtitles_panel.rs`, `Cargo.toml`):** Enabled `rfd` (already present in the Blitz dependency tree) as an optional dependency for the `native` feature and replaced `<input type="file">` with a regular `<button>` that spawns `rfd::AsyncFileDialog::new().add_filter(...)` asynchronously.
* **Suggested Upstream Fix:** Run Blitz's native `<input type="file">` picker via `rfd::AsyncFileDialog` off the main thread and sanitize MIME wildcards (`video/*`, `audio/*`) into valid extension filters.

---

### 8. OS-to-Window File Drag-and-Drop (`ondragover` / `ondrop`) Not Dispatched

* **Observed Symptom:** Dragging local media files from Windows Explorer onto the Blitz window does not trigger `ondragover` or `ondrop` handlers on `.vlc-root` (`src/main.rs`), leaving the dropzone card inert on native builds.
* **Root Cause:** Winit `WindowEvent::HoveredFile` / `WindowEvent::DroppedFile` events are not yet bridged to DOM `dragover` / `drop` events in `dioxus-native`.
* **Workaround (`src/components/home_hub.rs`):** Added a direct **Browse Files** button right inside the Home Hub dropzone card (`data-testid="dropzone-browse-files"`) wired to `open_native_media_dialog()` on Blitz Native and `<input type="file">` on Web/Desktop.
* **Suggested Upstream Fix:** Bridge Winit `HoveredFile` / `DroppedFile` / `HoveredFileCancelled` events to Blitz DOM `dragover` / `drop` / `dragleave` events with populated `FileData`.
