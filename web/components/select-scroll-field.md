# Select & Scroll Field

Dropdown select menus and compact numeric/value scroll wheel fields

```slint
import { M3Select, ScrollFieldSize, M3ScrollField } from "@material";
```

<DemoLink tab="inputs" />

## `M3Select`

Inherits `M3Control`

```slint
M3Select {
    label: "Region";
    model: ["Europe", "Americas", "Asia"];
    current-index <=> root.region;
    chosen(i) => { root.region = i; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `placeholder` | `in string` | `"—"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `ScrollFieldSize` (enum)

Material 3 Expressive scroll field sizes (1-2, 3, or 4 digits)

Values: `small`, `medium`, `large`

## `M3ScrollField`

Material 3 Expressive numeric scroll field supporting wheel scroll, chevron steppers, looping/finite bounds, and keyboard arrow navigation. (inherits `Rectangle`)

```slint
M3ScrollField {
    values: ["10", "20", "30", "40"];
    selected <=> root.step-index;
    size: ScrollFieldSize.medium;
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `minimum` | `in int` | `0` |
| `maximum` | `in int` | `99` |
| `value` | `in-out int` | `0` |
| `step` | `in int` | `1` |
| `looping` | `in bool` | `false` |
| `size` | `in ScrollFieldSize` | `ScrollFieldSize.small` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `changed(int)` |
