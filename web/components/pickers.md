# Date & Time Pickers

Inline and popup Material 3 date and time pickers

```slint
import { M3DatePicker, M3TimePicker, M3DatePickerPopup, M3TimePickerPopup } from "@material";
```

<DemoLink tab="inputs" />

## `M3DatePicker`

Material 3 calendar date picker dialog content. (inherits `Rectangle`)

```slint
M3DatePicker {
    year: 2026;
    month: 12;
    day: 26;
    date-selected(y, m, d) => { /* update */ }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `heading` | `in string` | `"Select date"` |
| `confirm-label` | `in string` | `"OK"` |
| `cancel-label` | `in string` | `"Cancel"` |
| `year` | `in-out int` | `2026` |
| `month` | `in-out int` | `12` |
| `day` | `in-out int` | `26` |

### Callbacks

| Signature |
|---|
| `cancelled()` |
| `confirmed(int, int, int)` |

## `M3TimePicker`

Material 3 time picker card with 24h/12h toggle and +/- steppers. (inherits `Rectangle`)

```slint
M3TimePicker {
    hour: 14;
    minute: 30;
    time-changed(h, m) => { /* update */ }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `heading` | `in string` | `"Select time"` |
| `confirm-label` | `in string` | `"OK"` |
| `cancel-label` | `in string` | `"Cancel"` |
| `hour` | `in-out int` | `14` |
| `minute` | `in-out int` | `30` |
| `use-24h` | `in-out bool` | `true` |

### Callbacks

| Signature |
|---|
| `cancelled()` |
| `confirmed(int, int)` |

## `M3DatePickerPopup`

Modal popup wrapper around `M3DatePicker` (matches material.slint.dev ergonomics). (inherits `PopupWindow`)

```slint
M3DatePickerPopup {
    open <=> root.date-open;
    confirmed(y, m, d) => { root.date-open = false; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `heading` | `in string` | `"Select date"` |
| `year` | `in-out int` | `2026` |
| `month` | `in-out int` | `12` |
| `day` | `in-out int` | `26` |
| `confirm-label` | `in string` | `"OK"` |
| `cancel-label` | `in string` | `"Cancel"` |

### Callbacks

| Signature |
|---|
| `confirmed(int, int, int)` |
| `cancelled()` |

## `M3TimePickerPopup`

Modal popup wrapper around `M3TimePicker` (matches material.slint.dev ergonomics). (inherits `PopupWindow`)

```slint
M3TimePickerPopup {
    open <=> root.time-open;
    confirmed(h, m) => { root.time-open = false; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `heading` | `in string` | `"Select time"` |
| `hour` | `in-out int` | `12` |
| `minute` | `in-out int` | `0` |
| `use-24h` | `in bool` | `true` |
| `confirm-label` | `in string` | `"OK"` |
| `cancel-label` | `in string` | `"Cancel"` |

### Callbacks

| Signature |
|---|
| `confirmed(int, int)` |
| `cancelled()` |
