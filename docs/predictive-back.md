# Predictive Back Gestures

**material-slint** implements an end-to-end predictive back gesture pipeline that works seamlessly across Android 14+ (`OnBackAnimationCallback`), Android 13 (`OnBackInvokedCallback`), Android 8–12 (`Key.Back`), and Desktop simulations.

## How it works

```mermaid
flowchart LR
    OS["Android 14+ BackEvent<br/>or Desktop Simulator"] --> Handler["MaterialSlintBackHandler<br/>(Kotlin, PRIORITY_DEFAULT)"]
    Handler --> Bridge["MaterialSlintBridge<br/>(JNI)"]
    Bridge --> Rust["material_slint::android<br/>BackGestureCallbacks"]
    Rust --> Host["M3BackHost<br/>(Slint state machine)"]
    Host --> Global["M3BackGesture<br/>(active, progress, eased, exit-progress, edge, dir)"]
    Global --> Target["Topmost open layer<br/>(Dialog / Sheet / Drawer / SubScreen / TabPage)"]
```

- When `can-go-back` is `false` (at the app root), `MaterialSlintBackHandler` unregisters its callback so the system performs its standard exit/home animation.
- When `can-go-back` is `true`, `M3BackGesture` drives live preview translation, corner rounding, scrim fade, and shadow on whichever topmost layer sets `back-preview: true`.
- Releasing to **cancel** springs `progress` back to `0` over 180 ms (cubic ease-out).
- Releasing to **commit** animates `exit-progress` to `1` over 180 ms and then fires `M3BackHost.back-committed()`.
- When `M3Motion.reduced-motion` is `true`, cancel and commit complete immediately without animation.
- A built-in 300 ms debounce prevents double-closing layers on rapid taps/callbacks.

## Single-topmost layer priority

Only **one** open layer should have `back-preview: true` at a time:

1. `M3Dialog` / `M3SheetDialog`
2. `M3RadioSheet`
3. `M3Sheet`
4. `M3SideSheet`
5. `M3NavigationDrawer`
6. `M3SubScreen`
7. `M3TabPage` (set `back-tab` to `previous-tab` only when no overlay or sub-screen is open)

Example wiring:

```slint
private property <bool> overlay-open:
    root.dialog-open || root.sheet-open || root.side-sheet-open || root.drawer-open;

M3TabPage {
    index: 1;
    current: root.page;
    back-tab: !root.overlay-open && !root.sub-screen-open ? root.previous-tab : -1;
}

M3NavigationDrawer {
    open: root.drawer-open;
    back-preview: root.drawer-open && !root.side-sheet-open && !root.sheet-open && !root.dialog-open;
    closed => { root.drawer-open = false; }
}

M3SideSheet {
    open: root.side-sheet-open;
    back-preview: root.side-sheet-open && !root.sheet-open && !root.dialog-open;
    closed => { root.side-sheet-open = false; }
}

M3Sheet {
    open: root.sheet-open;
    back-preview: root.sheet-open && !root.dialog-open;
    closed => { root.sheet-open = false; }
}
```

## Animation styles & vertical touch tracking

`M3BackGesture.style` selects the predictive-back curve and geometry (inspired by Decompose's `materialPredictiveBackAnimatable` and `AndroidPredictiveBackAnimatableV2`):

| Style | Behavior |
|---|---|
| `M3BackStyle.android-v2` (default) | Strong corner rounding (`32px`), `10%` shrink ratio, underlay scrim (`0.22`), and vertical drag tracking (`vertical-shift`) |
| `M3BackStyle.material` | Balanced corner rounding (`28px`), `8%` shrink ratio, underlay scrim (`0.22`), and vertical drag tracking |
| `M3BackStyle.slide` | Lightweight horizontal slide (`24px` corners, no vertical drift or shrink, subtle `0.12` scrim) |

For vertical drag tracking, call `start-back-gesture-at(edge, touch-y)` and `update-back-gesture-at(progress, edge, touch-y)` (with normalized `touch-y` in `0.0..=1.0`). The simpler `start-back-gesture(edge)` and `update-back-gesture(progress, edge)` wrappers remain available and default `touch-y` to `0.5`.

For configurable screen-to-screen animations, wrap destinations in `M3StackTransition` and pick an `M3TransitionKind`: `fade-through`, `shared-axis-x`, `shared-axis-y`, `slide`, or `none`.

## Exposing `M3BackHost` methods

Expose thin wrapper functions on your root window so Rust (JNI or tests) can drive `M3BackHost`:

```slint
public function start-back-gesture(edge: int) {
    back-host.start-back-gesture(edge);
}
public function start-back-gesture-at(edge: int, touch-y: float) {
    back-host.start-back-gesture-at(edge, touch-y);
}
public function update-back-gesture(progress: float, edge: int) {
    back-host.update-back-gesture(progress, edge);
}
public function update-back-gesture-at(progress: float, edge: int, touch-y: float) {
    back-host.update-back-gesture-at(progress, edge, touch-y);
}
public function cancel-back-gesture() {
    back-host.cancel-back-gesture();
}
public function commit-back() {
    back-host.commit-back();
}
```

## Testing on Desktop

- **Interactively:** Run `cargo run -p material-slint-gallery` and open the **Back** tab to scrub swipe progress, switch Left/Right edge, and test **Cancel** / **Commit** on tabs, sub-screens, drawers, side sheets, and bottom sheets.
- **Headless unit tests:** With `i-slint-backend-testing`, advance the mock clock past the 300 ms debounce between sequential commits:

```rust
i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(350));
ui.invoke_commit_back();
```
