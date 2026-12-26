# Loading & Progress

Morphing expressive loading indicators, contained loaders, wavy linear/circular progress, standard linear/circular progress, and delayed loaders

```slint
import { M3LoadingIndicator, M3WavyProgress, M3LinearProgress, M3CircularProgress, M3ContainedLoadingIndicator, M3CircularWavyProgress, M3DelayedLoader } from "@material";
```

<DemoLink tab="surfaces" />

## `M3LoadingIndicator`

Material 3 Expressive 7-shape morphing loading indicator. (inherits `Rectangle`)

```slint
M3LoadingIndicator {
    width: 48px;
    height: 48px;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `contained` | `in bool` | `false` |
| `ink` | `in color` | `self.contained ? M3Theme.on-primary-container : M3Theme.primary` |
| `container` | `in color` | `M3Theme.primary-container` |
| `speed` | `in float` | `1.0` |
| `label` | `in string` | `"Loading"` |

## `M3WavyProgress`

Material 3 Expressive wavy progress indicator (determinate or indeterminate). (inherits `Rectangle`)

```slint
M3WavyProgress {
    progress: 0.65;
    label: "Downloading...";
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `indeterminate` | `in bool` | `false` |
| `progress` | `in float` | `0` |
| `ink` | `in color` | `M3Theme.primary` |
| `track` | `in color` | `M3Theme.secondary-container` |
| `label` | `in string` | `"Progress"` |

## `M3LinearProgress`

Standard Material 3 linear progress indicator (determinate or indeterminate). (inherits `Rectangle`)

```slint
M3LinearProgress {
    progress: 0.5;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `indeterminate` | `in bool` | `false` |
| `progress` | `in float` | `0` |
| `ink` | `in color` | `M3Theme.primary` |
| `track` | `in color` | `M3Theme.secondary-container` |
| `label` | `in string` | `"Progress"` |

## `M3CircularProgress`

Standard Material 3 circular progress indicator (determinate or indeterminate). (inherits `Rectangle`)

```slint
M3CircularProgress {
    progress: 0.75;
    size: 40px;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `indeterminate` | `in bool` | `true` |
| `progress` | `in float` | `0` |
| `ink` | `in color` | `M3Theme.primary` |
| `track` | `in color` | `M3Theme.secondary-container` |
| `stroke-width` | `in length` | `4px` |
| `label` | `in string` | `"Progress"` |

## `M3ContainedLoadingIndicator`

Convenience preset for Material 3 Expressive ContainedLoadingIndicator. (inherits `M3LoadingIndicator`)

```slint
M3ContainedLoadingIndicator {
    size: 48px;
}
```

<DemoLink tab="surfaces" />

## `M3CircularWavyProgress`

Material 3 Expressive circular wavy progress indicator (determinate or indeterminate). (inherits `Rectangle`)

```slint
M3CircularWavyProgress {
    progress: 0.4;
    size: 48px;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `indeterminate` | `in bool` | `false` |
| `progress` | `in float` | `0` |
| `ink` | `in color` | `M3Theme.primary` |
| `track` | `in color` | `M3Theme.secondary-container` |
| `stroke-width` | `in length` | `4px` |
| `waves` | `in int` | `7` |
| `label` | `in string` | `"Progress"` |

## `M3DelayedLoader`

Anti-flash loading indicator: waits `delay` before appearing so quick tasks do not flash, and stays visible for at least `min-show` once shown. (inherits `Rectangle`)

```slint
M3DelayedLoader {
    loading: root.busy;
    delay: 300ms;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `active` | `in bool` | `false` |
| `delay` | `in duration` | `200ms` |
| `min-show` | `in duration` | `350ms` |
| `contained` | `in bool` | `false` |
| `label` | `in string` | `"Loading"` |
| `shown` | `out bool` | `false` |
