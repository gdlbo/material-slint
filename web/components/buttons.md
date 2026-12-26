# Buttons

Filled, tonal, elevated, outlined, text, and danger action buttons, connected button groups, and toggle buttons

```slint
import { ButtonVariant, ButtonShape, ButtonSize, M3Button, M3ButtonGroup, M3ToggleButton } from "@material";
```

<DemoLink tab="controls" />

## `ButtonVariant` (enum)

Values: `filled`, `tonal`, `elevated`, `outlined`, `text`, `danger`

## `ButtonShape` (enum)

Values: `standalone`, `leading`, `middle`, `trailing`

## `ButtonSize` (enum)

Material 3 Expressive 5-size scale (auto uses M3Density.control-height)

Values: `auto`, `xs`, `sm`, `md`, `lg`, `xl`

## `M3Button`

Inherits `M3Control`

```slint
M3Button {
    label: "Save";
    icon: M3Symbol.save;
    variant: ButtonVariant.filled;
    clicked => { /* save */ }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `variant` | `in ButtonVariant` | `ButtonVariant.filled` |
| `shape` | `in ButtonShape` | `ButtonShape.standalone` |
| `size` | `in ButtonSize` | `ButtonSize.auto` |
| `square` | `in bool` | `false` |
| `control-height` | `in length` | `root.size == ButtonSize.xs ? 32px : root.size == ButtonSize.sm ? 40px : root.size == Bu...` |
| `fill` | `in bool` | `false` |

## `M3ButtonGroup`

Material 3 Expressive connected button group with automatic leading/middle/trailing shapes. (inherits `Rectangle`)

```slint
M3ButtonGroup {
    M3Button { label: "Day"; shape: ButtonShape.leading; variant: ButtonVariant.tonal; }
    M3Button { label: "Week"; shape: ButtonShape.middle; variant: ButtonVariant.tonal; }
    M3Button { label: "Month"; shape: ButtonShape.trailing; variant: ButtonVariant.tonal; }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `-1` |
| `selected-variant` | `in ButtonVariant` | `ButtonVariant.filled` |
| `unselected-variant` | `in ButtonVariant` | `ButtonVariant.tonal` |
| `size` | `in ButtonSize` | `ButtonSize.auto` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3ToggleButton`

Material 3 Expressive stateful toggle button that morphs between rounded-square (unchecked) and full pill (checked) shapes. (inherits `M3Control`)

```slint
M3ToggleButton {
    label: "Bold";
    checked <=> root.bold;
    toggled(on) => { root.bold = on; }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `checked` | `in bool` | `false` |
| `variant` | `in ButtonVariant` | `ButtonVariant.tonal` |
| `size` | `in ButtonSize` | `ButtonSize.auto` |
| `control-height` | `in length` | `root.size == ButtonSize.xs ? 32px : root.size == ButtonSize.sm ? 40px : root.size == Bu...` |

### Callbacks

| Signature |
|---|
| `toggled(bool)` |
