# Radio

Radio button, vertical option group, and selectable radio list tile

```slint
import { M3RadioButton, M3RadioGroup, M3RadioTile } from "@material";
```

<DemoLink tab="inputs" />

## `M3RadioButton`

Inherits `M3Control`

```slint
M3RadioButton {
    label: "Option A";
    selected: root.choice == 0;
    clicked => { root.choice = 0; }
}
```

<DemoLink tab="inputs" />

### Callbacks

| Signature |
|---|
| `chosen()` |

## `M3RadioGroup`

Inherits `Rectangle`

```slint
M3RadioGroup {
    options: ["Small", "Medium", "Large"];
    selected <=> root.size-index;
    chosen(i) => { root.size-index = i; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `horizontal` | `in bool` | `false` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3RadioTile`

Full-row interactive radio tile matching `M3SwitchRow`. (inherits `M3Control`)

```slint
M3RadioTile {
    label: "Balanced";
    subtitle: "Recommended default";
    selected: root.profile == 1;
    clicked => { root.profile = 1; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `chosen()` |
