# Bottom & Side Sheets

Modal and standard bottom sheets, modal and standard side sheets, and direct radio option sheets

```slint
import { M3Sheet, M3StandardSheet, M3SideSheet, M3StandardSideSheet, M3RadioSheet } from "@material";
```

<DemoLink tab="surfaces" />

## `M3Sheet`

Modal bottom sheet: drag down by the header strip; release settles or closes by distance (>35%) and velocity (>500px/s). Supports Android 14+ predictive back animations via `back-preview`. (inherits `Rectangle`)

```slint
M3Sheet {
    open <=> root.sheet-open;
    back-preview: root.sheet-open;
    dismissible: true;
    heading: "Options";
    closed => { root.sheet-open = false; }
    // sheet content
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `dismissible` | `in bool` | `true` |
| `back-preview` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `closed()` |
| `dismiss-blocked()` |

## `M3StandardSheet`

Non-modal persistent standard bottom sheet: leaves the background interactive and toggles between `peek-height` and `expanded-height`. (inherits `Rectangle`)

```slint
M3StandardSheet {
    heading: "Inspector";
    // persistent bottom panel
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `expanded` | `in-out bool` | `false` |
| `peek-height` | `in length` | `72px` |
| `expanded-height` | `in length` | `280px` |
| `label` | `in string` | `"Bottom sheet"` |

## `M3SideSheet`

Modal side sheet sliding from the end edge with scrim, focus trap, Escape/Back dismissal, and predictive-back preview. (inherits `Rectangle`)

```slint
M3SideSheet {
    open <=> root.side-open;
    heading: "Filters";
    closed => { root.side-open = false; }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `back-preview` | `in bool` | `false` |
| `close-label` | `in string` | `"Close"` |
| `panel-max-width` | `in length` | `380px` |

### Callbacks

| Signature |
|---|
| `closed()` |

## `M3StandardSideSheet`

Non-modal docked inline side sheet for supporting panes on wide windows. (inherits `Rectangle`)

```slint
M3StandardSideSheet {
    heading: "Properties";
    // persistent side panel
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `close-label` | `in string` | `"Close"` |
| `panel-width` | `in length` | `320px` |

### Callbacks

| Signature |
|---|
| `closed()` |

## `M3RadioSheet`

Single-choice modal bottom sheet with grouped radio rows. (inherits `Rectangle`)

```slint
M3RadioSheet {
    open <=> root.picker-open;
    heading: "Choose mode";
    options: ["Auto", "Light", "Dark"];
    selected <=> root.mode;
    chosen(i) => { root.mode = i; }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-preview` | `in bool` | `false` |
| `default-badge` | `in string` | `"Default"` |
| `selected` | `in int` | `-1` |
| `default-index` | `in int` | `-1` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
| `closed()` |
