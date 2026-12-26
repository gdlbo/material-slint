# Floating Action Buttons

Standard, small, large, extended, and expandable floating action button menus for primary screen actions

```slint
import { FabSize, FabTone, M3FabMenuItem, M3Fab, M3ExtendedFab, M3FabMenu } from "@material";
```

<DemoLink tab="controls" />

## `FabSize` (enum)

M3 Expressive FAB sizes (40px small, 56px standard, 80px medium, 96px large)

Values: `small`, `standard`, `medium`, `large`

## `FabTone` (enum)

Values: `surface`, `primary`, `secondary`, `tertiary`

## `M3FabMenuItem` (struct)

| Field |
|---|
| `label: string` |
| `symbol: M3Symbol` |

## `M3Fab`

Inherits `M3Control`

```slint
M3Fab {
    icon: M3Symbol.add;
    label: "New item";
    size: FabSize.normal;
    tone: FabTone.primary;
    clicked => { root.create(); }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.add` |
| `label` | `in string` | `"Action"` |
| `size` | `in FabSize` | `FabSize.standard` |
| `tone` | `in FabTone` | `FabTone.primary` |

## `M3ExtendedFab`

Inherits `M3Control`

```slint
M3ExtendedFab {
    icon: M3Symbol.edit;
    label: "Compose";
    clicked => { root.compose(); }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.add` |
| `expanded` | `in bool` | `true` |
| `size` | `in FabSize` | `FabSize.standard` |
| `tone` | `in FabTone` | `FabTone.primary` |

## `M3FabMenu`

Material 3 Expressive FAB menu expanding 2-6 pill action items above a toggle FAB. (inherits `Rectangle`)

```slint
M3FabMenu {
    open <=> root.fab-open;
    items: [
        { icon: M3Symbol.edit, label: "Note" },
        { icon: M3Symbol.calendar, label: "Event" },
    ];
    chosen(i) => { root.handle-fab(i); }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in-out bool` | `false` |
| `enabled` | `in bool` | `true` |
| `icon` | `in M3Symbol` | `M3Symbol.add` |
| `label` | `in string` | `"Create"` |
| `tone` | `in FabTone` | `FabTone.primary` |

### Callbacks

| Signature |
|---|
| `item-clicked(int)` |
