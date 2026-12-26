# Avatar, Badge & Status

User initials/image avatars, notification badges, status pills, and bottom status bars

```slint
import { M3Avatar, M3Badge, M3StatusTone, M3StatusPill, M3StatusBar } from "@material";
```

<DemoLink tab="controls" />

## `M3Avatar`

Material 3 & Expressive avatar supporting photo, icon, or initials monogram inside either a circle or any `M3ShapeKind` silhouette. (inherits `Rectangle`)

```slint
M3Avatar {
    text: "MS";
    size: 40px;
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `symbol` | `in M3Symbol` | `M3Symbol.none` |
| `size` | `in length` | `40px` |
| `container` | `in color` | `M3Theme.primary-container` |
| `ink` | `in color` | `M3Theme.on-primary-container` |
| `shape` | `in M3ShapeKind` | `M3ShapeKind.circle` |

## `M3Badge`

Material 3 notification badge: compact 6px dot when `dot` is true, or pill displaying `count` (clamped as `<max-count>+`). (inherits `Rectangle`)

```slint
M3Badge {
    count: 3;
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `count` | `in int` | `0` |
| `dot` | `in bool` | `false` |
| `max-count` | `in int` | `99` |
| `container` | `in color` | `M3Theme.error` |
| `ink` | `in color` | `M3Theme.on-error` |

## `M3StatusTone` (enum)

Values: `neutral`, `info`, `success`, `warning`, `error`

## `M3StatusPill`

Inherits `M3Control`

```slint
M3StatusPill {
    label: "Connected";
    tone: M3StatusTone.success;
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `tone` | `in M3StatusTone` | `M3StatusTone.neutral` |

## `M3StatusBar`

Inherits `Rectangle`

```slint
M3StatusBar {
    text: "Ready";
    tone: M3StatusTone.neutral;
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `tone` | `in M3StatusTone` | `M3StatusTone.neutral` |
