# Icon Buttons

Compact icon-only actions and stateful toggle icon buttons with optional Material 3 Expressive width variants

```slint
import { IconButtonVariant, IconButtonWidth, M3IconButton, M3IconToggleButton } from "@material";
```

<DemoLink tab="controls" />

## `IconButtonVariant` (enum)

Values: `standard`, `filled`, `tonal`, `outlined`

## `IconButtonWidth` (enum)

Material 3 Expressive icon button width variants

Values: `narrow`, `default-width`, `wide`

## `M3IconButton`

Inherits `M3Control`

```slint
M3IconButton {
    icon: M3Symbol.settings;
    label: "Settings";
    variant: IconButtonVariant.standard;
    clicked => { root.open-settings(); }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `variant` | `in IconButtonVariant` | `IconButtonVariant.standard` |
| `width-variant` | `in IconButtonWidth` | `IconButtonWidth.default-width` |
| `size` | `in length` | `M3Density.icon-button-size` |

## `M3IconToggleButton`

Material 3 Expressive toggleable icon button (morphs circle <-> rounded square). (inherits `M3Control`)

```slint
M3IconToggleButton {
    icon: M3Symbol.star;
    label: "Favorite";
    checked <=> root.favorite;
    toggled(on) => { root.favorite = on; }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `checked-icon` | `in M3Symbol` | `M3Symbol.none` |
| `checked` | `in bool` | `false` |
| `variant` | `in IconButtonVariant` | `IconButtonVariant.tonal` |
| `width-variant` | `in IconButtonWidth` | `IconButtonWidth.default-width` |
| `size` | `in length` | `M3Density.icon-button-size` |

### Callbacks

| Signature |
|---|
| `toggled(bool)` |
