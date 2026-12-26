# Base Control

Shared interactive base component providing Material 3 state layers, hover/press ripples, keyboard focus rings, and touch/pointer handling

```slint
import { M3Control } from "@material";
```

<DemoLink tab="controls" />

## `M3Control`

Shared pointer, keyboard, accessibility, and state-layer behavior, including a touch-point ripple and reduced-motion fallback. (inherits `Rectangle`)

```slint
M3Control {
    height: 40px;
    border-radius: M3Shape.radius-sm;
    background: M3Theme.surface-container;
    clicked => { /* action */ }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `enabled` | `in bool` | `true` |
| `ink` | `in color` | `M3Theme.on-surface` |
| `hover-layer` | `in color` | `root.ink.with-alpha(0.08)` |
| `state-layer-enabled` | `in bool` | `true` |
| `is-pressed` | `out bool` | `root.enabled && (pointer.pressed \|\| root.key-down)` |
| `has-focus` | `out bool` | `focus-target.has-focus` |
| `is-hovered` | `out bool` | `pointer.has-hover && !root.pointer-focus` |
| `keyboard-focus` | `out bool` | `root.enabled && root.has-focus && !root.pointer-focus` |

### Callbacks

| Signature |
|---|
| `clicked()` |
| `navigation-key(string) -> EventResult` |
