# Checkbox

Checkbox control supporting checked, unchecked, and indeterminate states, plus a full-row tile wrapper

```slint
import { M3Checkbox, M3CheckboxTile } from "@material";
```

<DemoLink tab="inputs" />

## `M3Checkbox`

Inherits `M3Control`

```slint
M3Checkbox {
    label: "Enable backups";
    checked <=> root.backups;
    toggled(on) => { root.backups = on; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `indeterminate` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `toggled(bool)` |

## `M3CheckboxTile`

Full-row interactive checkbox tile matching `M3SwitchRow`. (inherits `M3Control`)

```slint
M3CheckboxTile {
    label: "Auto-update";
    subtitle: "Download updates in the background";
    checked <=> root.auto-update;
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `checked` | `in bool` | `false` |
| `indeterminate` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `toggled(bool)` |
