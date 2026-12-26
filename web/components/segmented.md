# Segmented Control

Connected single-select option bar where the active segment animates to a full pill with a checkmark

```slint
import { M3Segmented } from "@material";
```

<DemoLink tab="theme" />

## `M3Segmented`

Connected segmented control where the selected option becomes a full pill. (inherits `Rectangle`)

```slint
M3Segmented {
    options: ["System", "Light", "Dark"];
    selected: root.theme-mode;
    chosen(i) => { M3Theme.apply-mode(i); }
}
```

<DemoLink tab="theme" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `-1` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
