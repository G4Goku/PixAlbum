# Step 5B — Room to work

Goal: the spread gets the screen when designing by hand, with the view keys Photoshop users know.

## Decisions (owner, 2026-12-30)
- Keys as in Photoshop: F is full screen (F11 too) and K the photo frame, which was F until now.
- Full screen shows the spread, the tool bar and a thin top bar only; Tab or an edge arrow brings panels back.

## How it works
- **Panels (`store/panels.ts`):** one layout for the window (saved in the webview's storage) and one for full screen (empty at each start, never saved), so leaving full screen finds the window's panels as they were. Hidden panels stay mounted (`display: none`) and keep their scroll and thumbnails. `setTab` of the left and right panels opens a hidden panel.
- **Full screen:** Tauri's `setFullscreen` (capability `core:window:allow-set-fullscreen`), with the app menu and status bar taken out of the page. It ends with the open spread or on another page. Esc clears the selection, then leaves full screen, then goes to all spreads.
- **The middle stays put:** a zoomed view moves by half the change when the canvas changes size; "fit" fits again.
- **View tools (`lib/editor/viewTool.ts`, `useViewPointer.ts`):** the hand (H, Space, middle button) and zoom (Z, Ctrl+Space; Alt for out) get the mouse before crop and element work. Zoom steps stop at Photoshop's round percentages (`zoomStop`). Ctrl or Alt with the wheel zooms at the pointer.
- **Tab** belongs to someone walking through the buttons with the keyboard. `lib/focusWalk.ts` follows that itself, because `:focus-visible` also turns on for a clicked button once any key goes down. F6 goes to the top bar's buttons.
- **Ctrl+1** shows the actual size in the spread editor; the app-wide Ctrl+1 (Library) took it before.

## Not in this step
- Panels that slide out at the screen's edge; full screen on other pages; turning the canvas.
- Alt+drag to duplicate: Alt while dragging turns snapping off. Ctrl+D duplicates.

## Tasks
- [x] A Panels, small menu, full screen and their keys
- [x] B Hand and zoom tools, held keys, round zoom steps, palette and help

## Results
Checked 2026-12-30; in the installed app since 0.8.0: 307 UI tests, typecheck, biome, clippy and tests of `pixalbum`. No drawing code changed.

Live, in a separate test identity with a copy of the sample project, with mouse and key events sent to the page:
- The 12 × 12 in spread goes from 22 % (1280 × 800 window, all panels) to 62 % in full screen on a 1536 × 864 screen; back from a normal and a maximized window to the same size and panels.
- Zoom keeps the point under the pointer; no view tool selected or changed an element; Space works right after a click on a tool; crop and typing work in full screen, and Space or Alt+wheel leaves crop mode on.
- A photo dragged from a reopened panel lands; Tab during the drag is ignored. Panels and the small menu are remembered after the page loads again.
- At 960 × 600 "All spreads" shows its icon only, so the top bar fits.
- **Not tested with a real keyboard:** Alt+click and Ctrl+Space, where Windows itself may take a key (the window menu, an input-language switch).
