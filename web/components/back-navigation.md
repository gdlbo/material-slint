# Back Navigation

Predictive back gesture state machine, swipe-preview tab pages, sub-screens, and configurable stack transitions. See [Predictive Back Gestures](/guide/predictive-back) for the full Android + Desktop pipeline

```slint
import { M3TransitionKind, M3BackHost, M3TabPage, M3SubScreen, M3StackTransition } from "@material";
```

<DemoLink tab="back" />

## `M3TransitionKind` (enum)

Transition style for `M3StackTransition` (inspired by Decompose stack animators)

Values: `fade-through`, `shared-axis-x`, `shared-axis-y`, `slide`, `none`

## `M3BackHost`

Reusable predictive back gesture host. Drives M3BackGesture from Android 14+ OnBackAnimationCallback events (or desktop simulation) and captures Key.Back on Android <13 while `can-go-back` is true. (inherits `FocusScope`)

```slint
back-host := M3BackHost {
    width: parent.width;
    height: parent.height;
    can-go-back: root.page > 0 || root.sheet-open;
    back-committed => { root.handle-back(); }
    // root content
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `can-go-back` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `back-committed()` |

### Functions

| Signature |
|---|
| `reset-back-gesture()` |
| `start-back-gesture(edge: int)` |
| `start-back-gesture-at(edge: int, touch-y: float)` |
| `update-back-gesture(progress: float, edge: int)` |
| `update-back-gesture-at(progress: float, edge: int, touch-y: float)` |
| `cancel-back-gesture()` |
| `commit-back()` |

## `M3TabPage`

Top-level destination page with spatial fade-through and live predictive-back preview + underlay reveal of `back-tab`. (inherits `Rectangle`)

```slint
M3TabPage {
    index: 1;
    current: root.page;
    back-tab: root.previous-tab;
    // page content
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-tab` | `in int` | `-1` |
| `enter-delay` | `in duration` | `90ms` |
| `slide-duration` | `in duration` | `300ms` |

## `M3SubScreen`

Reusable list->detail sub-screen with header, back button, scrollable body, and predictive-back edge-swipe preview. (inherits `Rectangle`)

```slint
M3SubScreen {
    heading: "Stick calibration";
    back-label: "Back";
    show-back: true;
    back => { root.sub-open = false; }
    // sub-screen body
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-label` | `in string` | `"Back"` |
| `show-back` | `in bool` | `true` |
| `back-preview` | `in bool` | `false` |
| `bottom-space` | `in length` | `24px` |
| `bottom-inset` | `in length` | `0px` |

### Callbacks

| Signature |
|---|
| `back()` |

## `M3StackTransition`

Configurable stack destination container supporting Decompose-style transition presets and live predictive-back vertical touch tracking + underlay scrim. (inherits `Rectangle`)

```slint
M3StackTransition {
    kind: M3TransitionKind.shared-axis-x;
    active: root.step == 2;
    // destination content
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-index` | `in int` | `-1` |
| `transition` | `in M3TransitionKind` | `M3TransitionKind.shared-axis-x` |
| `slide-duration` | `in duration` | `300ms` |
