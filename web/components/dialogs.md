# Dialogs & Modal

Centered alert dialogs, mobile sheet dialogs, full-screen dialogs, and generic modal overlays

```slint
import { M3Dialog, M3SheetDialog, M3FullScreenDialog, M3Modal } from "@material";
```

<DemoLink tab="surfaces" />

## `M3Dialog`

Centered confirmation dialog (desktop convention) with focus trap. (inherits `Rectangle`)

```slint
M3Dialog {
    heading: "Reset settings?";
    detail: "All custom values return to defaults.";
    confirm-label: "Reset";
    cancel-label: "Cancel";
    destructive: true;
    confirmed => { root.reset(); }
    cancelled => { root.dialog-open = false; }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `confirm-label` | `in string` | `"Confirm"` |
| `cancel-label` | `in string` | `"Cancel"` |
| `icon` | `in M3Symbol` | `M3Symbol.warning` |
| `destructive` | `in bool` | `false` |
| `ready` | `in bool` | `true` |
| `dismissible` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `cancelled()` |
| `confirmed()` |

## `M3SheetDialog`

Confirmation presented as a predictive-back-aware modal bottom sheet. (inherits `Rectangle`)

```slint
M3SheetDialog {
    open <=> root.confirm-open;
    heading: "Confirm action";
    confirm-label: "Continue";
    cancel-label: "Cancel";
    confirmed => { root.apply(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `back-preview` | `in bool` | `false` |
| `confirm-label` | `in string` | `"Confirm"` |
| `cancel-label` | `in string` | `"Cancel"` |
| `icon` | `in M3Symbol` | `M3Symbol.warning` |
| `destructive` | `in bool` | `false` |
| `ready` | `in bool` | `true` |
| `dismissible` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `cancelled()` |
| `confirmed()` |

## `M3FullScreenDialog`

Material 3 full-screen dialog with top header bar, save/action button, scrollable body, Escape/Back dismissal, and predictive-back preview. (inherits `Rectangle`)

```slint
M3FullScreenDialog {
    open <=> root.editor-open;
    heading: "Edit profile";
    action-label: "Save";
    saved => { root.save(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `back-preview` | `in bool` | `false` |
| `action-label` | `in string` | `"Save"` |
| `action-enabled` | `in bool` | `true` |
| `close-label` | `in string` | `"Close"` |

### Callbacks

| Signature |
|---|
| `cancelled()` |
| `confirmed()` |

## `M3Modal`

Low-level modal scrim backdrop blocking background pointer events and centering `@children`. (inherits `Rectangle`)

```slint
M3Modal {
    open <=> root.modal-open;
    // custom modal contents
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `dismissible` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `clicked()` |
