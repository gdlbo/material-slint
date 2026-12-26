# Window & Adaptive Scaffolds

Themed window wrapper, responsive navigation suite scaffold, and canonical master/detail/supporting pane containers

```slint
import { M3Window, M3NavigationSuiteScaffold, M3MasterPane, M3DetailPane, M3SupportingPane } from "@material";
```

<DemoLink tab="back" />

## `M3Window`

Root window preset wired to M3Theme surface, typography, and native Palette sync. (inherits `Window`)

```slint
export component AppWindow inherits M3Window {
    title: "My App";
    // content
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `disable-hover` | `in-out bool` | `false` |

## `M3NavigationSuiteScaffold`

Adaptive navigation shell inspired by Material 3 NavigationSuiteScaffold. Switches automatically between bottom bar/dock (compact), collapsed rail (medium), expanded rail (expanded), and permanent drawer (large / extra-large). (inherits `Rectangle`)

```slint
M3NavigationSuiteScaffold {
    destinations: [
        { icon: M3Symbol.home, label: "Home" },
        { icon: M3Symbol.settings, label: "Settings" },
    ];
    current <=> root.page;
    // active page content
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `prefer-dock` | `in bool` | `false` |
| `header-symbol` | `in M3Symbol` | `M3Symbol.star` |
| `width-class` | `out M3WidthClass` | `M3Adaptive.width-class(root.width)` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3MasterPane`

Primary list pane for canonical list-detail layouts. Always visible when `two-pane` is true, or on compact screens while `detail-open` is false. (inherits `Rectangle`)

```slint
HorizontalLayout {
    M3MasterPane { /* list pane */ }
    M3DetailPane { /* detail pane */ }
    M3SupportingPane { /* optional inspector */ }
}
```

<DemoLink tab="back" />

### Properties

| Name | Type | Default |
|---|---|---|
| `two-pane` | `in bool` | `true` |
| `detail-open` | `in bool` | `false` |
| `pane-width` | `in length` | `320px` |

## `M3DetailPane`

Detail pane for canonical list-detail layouts with live predictive-back preview when displayed full-screen on compact windows. (inherits `Rectangle`)

### Properties

| Name | Type | Default |
|---|---|---|
| `two-pane` | `in bool` | `true` |
| `detail-open` | `in bool` | `false` |
| `back-preview` | `in bool` | `false` |

## `M3SupportingPane`

Secondary supporting pane for wide windows (hidden smoothly when closed or narrow). (inherits `Rectangle`)

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `pane-width` | `in length` | `320px` |
