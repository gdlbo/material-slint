# Switch

Material 3 binary toggle switch and full-width labeled switch row

```slint
import { M3Switch, M3SwitchRow } from "@material";
```

<DemoLink tab="inputs" />

## `M3Switch`

Material 3 Expressive switch with icon inside the thumb. Thumb morphs from 24px to 28px while pressed and springs between ends. (inherits `M3Control`)

```slint
M3Switch {
    checked <=> root.enabled;
    label: "Notifications";
    toggled(on) => { root.set-enabled(on); }
}
```

<DemoLink tab="inputs" />

### Callbacks

| Signature |
|---|
| `toggled(bool)` |

## `M3SwitchRow`

Inherits `M3Control`

```slint
M3SwitchRow {
    label: "Dark mode";
    description: "Match system theme or override manually";
    checked <=> root.dark;
    toggled(on) => { root.dark = on; }
}
```

<DemoLink tab="inputs" />

### Callbacks

| Signature |
|---|
| `toggled(bool)` |
