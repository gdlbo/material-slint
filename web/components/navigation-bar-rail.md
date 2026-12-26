# Navigation Bar & Rail

Bottom navigation bar, compact short navigation bar, vertical navigation rail, and shared destination types

```slint
import { M3NavDestination, M3NavItem, M3NavigationBar, M3NavigationRail, M3ShortNavigationBar } from "@material";
```

<DemoLink tab="theme" nav="adaptive" label="Try Adaptive Navigation" />

## `M3NavDestination` (struct)

| Field |
|---|
| `label: string` |
| `symbol: M3Symbol` |
| `custom-icon: image` |
| `badge-count: int` |
| `badge-dot: bool` |

## `M3NavItem`

Inherits `M3Control`

### Properties

| Name | Type | Default |
|---|---|---|
| `symbol` | `in M3Symbol` | `M3Symbol.none` |
| `expanded` | `in bool` | `false` |
| `badge-count` | `in int` | `0` |
| `badge-dot` | `in bool` | `false` |

## `M3NavigationBar`

Inherits `Rectangle`

```slint
M3NavigationBar {
    destinations: [
        { icon: M3Symbol.home, label: "Home" },
        { icon: M3Symbol.star, label: "Saved" },
        { icon: M3Symbol.settings, label: "Settings" },
    ];
    current <=> root.tab;
}
```

<DemoLink tab="theme" nav="adaptive" label="Try Adaptive Navigation" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `label` | `in string` | `"Sections"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3NavigationRail`

Adaptive navigation rail (84px) or expanded drawer (220px). (inherits `Rectangle`)

```slint
M3NavigationRail {
    destinations: [
        { icon: M3Symbol.home, label: "Home" },
        { icon: M3Symbol.settings, label: "Settings" },
    ];
    current <=> root.tab;
}
```

<DemoLink tab="theme" nav="adaptive" label="Try Adaptive Navigation" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `expanded` | `in bool` | `false` |
| `header-symbol` | `in M3Symbol` | `M3Symbol.none` |
| `top-inset` | `in length` | `0px` |
| `left-inset` | `in length` | `0px` |
| `bottom-inset` | `in length` | `0px` |
| `label` | `in string` | `"Sections"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3ShortNavigationBar`

Compact horizontal Material 3 Expressive navigation bar for short/landscape windows. (inherits `Rectangle`)

```slint
M3ShortNavigationBar {
    destinations: [
        { icon: M3Symbol.home, label: "Home" },
        { icon: M3Symbol.list, label: "Items" },
    ];
    current <=> root.tab;
}
```

<DemoLink tab="theme" nav="adaptive" label="Try Adaptive Navigation" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `label` | `in string` | `"Sections"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
