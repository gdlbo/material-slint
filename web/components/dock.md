# Dock & Keep-Alive Pages

Bottom/side dock bars, docked toolbars, and keep-alive page containers that preserve scroll/input state when switching tabs

```slint
import { M3Dock, M3DockedToolbar, M3KeepAlivePage } from "@material";
```

<DemoLink tab="theme" nav="dock" label="Open with Floating Dock" />

## `M3Dock`

Material 3 Expressive floating or docked navigation dock. (inherits `Rectangle`)

```slint
M3Dock {
    // docked actions
}
```

<DemoLink tab="theme" nav="dock" label="Open with Floating Dock" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `floating` | `in bool` | `true` |
| `vibrant` | `in bool` | `false` |
| `label` | `in string` | `"Dock"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3DockedToolbar`

Full-width Material 3 Expressive docked bottom toolbar. (inherits `Rectangle`)

```slint
M3DockedToolbar {
    M3Button { label: "Cancel"; variant: ButtonVariant.text; }
    M3Button { label: "Save"; variant: ButtonVariant.filled; }
}
```

<DemoLink tab="theme" nav="dock" label="Open with Floating Dock" />

### Properties

| Name | Type | Default |
|---|---|---|
| `vibrant` | `in bool` | `false` |

## `M3KeepAlivePage`

Page slot that stays mounted in the tree when inactive so older pages keep their scroll position, text inputs, and internal state when switching tabs in a dock, navigation bar, or rail. (inherits `Rectangle`)

```slint
M3KeepAlivePage {
    active: root.tab == 0;
    // state stays mounted while hidden
}
```

<DemoLink tab="theme" nav="dock" label="Open with Floating Dock" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-tab` | `in int` | `-1` |
| `enter-delay` | `in duration` | `60ms` |
| `slide-duration` | `in duration` | `280ms` |
