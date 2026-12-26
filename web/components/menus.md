# Menus & Overflow

Dropdown menus and trailing three-dot overflow menus

```slint
import { M3MenuEntry, M3Menu, M3MenuItem, M3OverflowMenu } from "@material";
```

<DemoLink tab="surfaces" />

## `M3MenuEntry` (struct)

| Field |
|---|
| `label: string` |
| `symbol: M3Symbol` |
| `shortcut: string` |
| `enabled: bool` |
| `destructive: bool` |
| `divider-before: bool` |

## `M3Menu`

Standalone anchored Material 3 popup menu supporting leading icons, trailing keyboard shortcuts, and item dividers. (inherits `Rectangle`)

```slint
M3Menu {
    entries: [
        { label: "Rename", icon: M3Symbol.edit },
        { label: "Delete", icon: M3Symbol.trash, destructive: true },
    ];
    chosen(i) => { root.handle-menu(i); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `menu-width` | `in length` | `224px` |
| `anchor-offset-y` | `in length` | `4px` |

### Callbacks

| Signature |
|---|
| `item-clicked(int)` |

### Functions

| Signature |
|---|
| `show-menu()` |
| `close-menu()` |

## `M3MenuItem` (struct)

| Field |
|---|
| `label: string` |
| `symbol: M3Symbol` |
| `enabled: bool` |
| `destructive: bool` |

## `M3OverflowMenu`

Inherits `M3Control`

```slint
M3OverflowMenu {
    items: [
        { label: "Refresh", icon: M3Symbol.refresh },
        { label: "About", icon: M3Symbol.info },
    ];
    chosen(i) => { root.handle-overflow(i); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `label` | `in string` | `"More actions"` |
| `menu-width` | `in length` | `210px` |

### Callbacks

| Signature |
|---|
| `item-clicked(int)` |
