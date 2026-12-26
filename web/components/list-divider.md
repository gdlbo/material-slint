# List Item & Divider

Structured list rows with leading icons/avatars, overline/subtitle, trailing badges or chevrons, and horizontal/vertical dividers

```slint
import { M3ListItem, M3Divider } from "@material";
```

<DemoLink tab="inputs" />

## `M3ListItem`

Row of a grouped M3 Expressive list: small inner radii, larger outer corners. (inherits `M3Control`)

```slint
M3ListItem {
    heading: "Bluetooth";
    subtitle: "Connected";
    icon: M3Symbol.settings;
    chevron: true;
    first: true;
    last: true;
    clicked => { root.open-bluetooth(); }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `selected` | `in bool` | `false` |
| `chevron` | `in bool` | `false` |
| `first` | `in bool` | `true` |
| `last` | `in bool` | `true` |

## `M3Divider`

Inherits `Rectangle`

```slint
M3Divider {}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `vertical` | `in bool` | `false` |
| `inset-start` | `in length` | `0px` |
| `inset-end` | `in length` | `0px` |
