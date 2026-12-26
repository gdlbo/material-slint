# Sliders

Single-value, centered bipolar, vertical, and dual-thumb range sliders with optional discrete stops and value labels

```slint
import { M3Slider, M3RangeSlider, M3CenteredSlider, M3VerticalSlider } from "@material";
```

<DemoLink tab="inputs" />

## `M3Slider`

Expressive slider. Emits `released` once when the pointer lifts and once per keyboard step. (inherits `Rectangle`)

```slint
M3Slider {
    label: "Volume";
    unit: "%";
    minimum: 0;
    maximum: 100;
    value: root.volume;
    released(v) => { root.volume = v; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `unit` | `in string` | `""` |
| `minimum` | `in int` | `0` |
| `maximum` | `in int` | `100` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `changed(int)` |
| `released(int)` |

## `M3RangeSlider`

Two-handle range slider; each handle is a separate keyboard focus stop. Emits `released(which, value)` (0 = low, 1 = high). (inherits `Rectangle`)

```slint
M3RangeSlider {
    label: "Range";
    unit: "%";
    low: root.min-v;
    high: root.max-v;
    released(which, v) => { /* which: 0=low, 1=high */ }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `unit` | `in string` | `""` |
| `minimum` | `in int` | `0` |
| `maximum` | `in int` | `100` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `released(int, int)` |

## `M3CenteredSlider`

Material 3 Expressive bipolar slider expanding active track from `center`. (inherits `Rectangle`)

```slint
M3CenteredSlider {
    label: "Balance";
    minimum: -50;
    maximum: 50;
    value: root.balance;
    released(v) => { root.balance = v; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `unit` | `in string` | `""` |
| `minimum` | `in int` | `-100` |
| `maximum` | `in int` | `100` |
| `center` | `in int` | `0` |
| `value` | `in int` | `0` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `changed(int)` |
| `released(int)` |

## `M3VerticalSlider`

Material 3 Expressive vertical slider. (inherits `Rectangle`)

```slint
M3VerticalSlider {
    height: 180px;
    minimum: 0;
    maximum: 100;
    value: root.gain;
    released(v) => { root.gain = v; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `unit` | `in string` | `""` |
| `minimum` | `in int` | `0` |
| `maximum` | `in int` | `100` |
| `value` | `in int` | `50` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `changed(int)` |
| `released(int)` |
