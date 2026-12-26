# App Bar & Toolbars

Top app bars (small, center-aligned, medium, large) plus horizontal and vertical floating toolbars

```slint
import { TopAppBarVariant, M3TopAppBar, M3FloatingToolbar, M3VerticalFloatingToolbar } from "@material";
```

<DemoLink tab="theme" nav="adaptive" label="Try in Live Demo" />

## `TopAppBarVariant` (enum)

Values: `small`, `center-aligned`, `medium`, `large`

## `M3TopAppBar`

Inherits `Rectangle`

```slint
M3TopAppBar {
    title: "Settings";
    variant: TopAppBarVariant.small;
    show-back: true;
    back => { root.go-back(); }
}
```

<DemoLink tab="theme" nav="adaptive" label="Try in Live Demo" />

### Properties

| Name | Type | Default |
|---|---|---|
| `variant` | `in TopAppBarVariant` | `TopAppBarVariant.small` |
| `navigation-icon` | `in M3Symbol` | `M3Symbol.none` |
| `navigation-label` | `in string` | `"Navigate"` |
| `scrolled` | `in bool` | `false` |
| `top-inset` | `in length` | `0px` |

### Callbacks

| Signature |
|---|
| `navigation-clicked()` |

## `M3FloatingToolbar`

Material 3 Expressive horizontal floating pill toolbar (64px default height). (inherits `Rectangle`)

```slint
M3FloatingToolbar {
    M3IconButton { icon: M3Symbol.edit; label: "Edit"; }
    M3IconButton { icon: M3Symbol.share; label: "Share"; }
}
```

<DemoLink tab="theme" nav="adaptive" label="Try in Live Demo" />

### Properties

| Name | Type | Default |
|---|---|---|
| `vibrant` | `in bool` | `false` |

## `M3VerticalFloatingToolbar`

Material 3 Expressive vertical floating pill toolbar (64px default width). (inherits `Rectangle`)

```slint
M3VerticalFloatingToolbar {
    M3IconButton { icon: M3Symbol.add; label: "Add"; }
    M3IconButton { icon: M3Symbol.trash; label: "Delete"; }
}
```

<DemoLink tab="theme" nav="adaptive" label="Try in Live Demo" />

### Properties

| Name | Type | Default |
|---|---|---|
| `vibrant` | `in bool` | `false` |
