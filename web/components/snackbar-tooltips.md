# Snackbar & Tooltips

Transient bottom snackbar notifications plus plain and rich hover/focus tooltips

```slint
import { M3Snackbar, M3Tooltip, M3RichTooltip } from "@material";
```

<DemoLink tab="surfaces" />

## `M3Snackbar`

Transient message: auto-hides or dismisses on tap/swipe. (inherits `Rectangle`)

```slint
snackbar := M3Snackbar {
    has-close-button: true;
    close-label: "Dismiss";
    action-label: "Undo";
    action => { root.undo(); }
}
// Trigger from callback:
// snackbar.show-message("Saved", false);
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `has-close-button` | `in bool` | `false` |
| `close-label` | `in string` | `"Dismiss"` |

### Callbacks

| Signature |
|---|
| `action()` |

### Functions

| Signature |
|---|
| `show-message(value: string, is-error: bool)` |
| `dismiss()` |

## `M3Tooltip`

Inherits `Rectangle`

```slint
M3Tooltip {
    text: "Copy link";
    // trigger target
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `below` | `in bool` | `true` |

## `M3RichTooltip`

Material 3 rich tooltip card with optional heading and action button. (inherits `Rectangle`)

```slint
M3RichTooltip {
    heading: "Predictive back";
    detail: "Swipe from either edge to preview the previous screen.";
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `below` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `action-clicked()` |
