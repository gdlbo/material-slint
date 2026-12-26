# Split Button

Primary action paired with a trailing menu trigger for secondary options

```slint
import { M3SplitButton } from "@material";
```

<DemoLink tab="controls" />

## `M3SplitButton`

Material 3 Expressive split button combining a default primary action with a connected trailing menu trigger that morphs and rotates when opened. (inherits `Rectangle`)

```slint
M3SplitButton {
    label: "Export";
    icon: M3Symbol.share;
    clicked => { root.export-default(); }
    menu-clicked => { root.open-export-menu(); }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `variant` | `in ButtonVariant` | `ButtonVariant.filled` |
| `enabled` | `in bool` | `true` |
| `control-height` | `in length` | `M3Density.control-height` |
| `menu-width` | `in length` | `200px` |
| `menu-label` | `in string` | `"More options"` |

### Callbacks

| Signature |
|---|
| `primary-clicked()` |
| `item-clicked(int)` |
