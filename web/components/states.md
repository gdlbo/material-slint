# States & Pull-to-Refresh

Skeleton placeholders, empty states, error states, inline banners, and pull-to-refresh wrappers

```slint
import { M3Skeleton, M3EmptyState, M3ErrorState, M3Banner, M3PullToRefresh } from "@material";
```

<DemoLink tab="surfaces" />

## `M3Skeleton`

Tonal skeleton placeholder block; pulses gently unless reduced-motion is enabled. (inherits `Rectangle`)

```slint
M3Skeleton {
    height: 20px;
    border-radius: 6px;
}
```

<DemoLink tab="surfaces" />

## `M3EmptyState`

Structured empty/error state with icon tile, message, and optional action. (inherits `Rectangle`)

```slint
M3EmptyState {
    icon: M3Symbol.list;
    heading: "No items yet";
    detail: "Create an item to get started.";
    action-label: "Create";
    action => { root.create(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.info` |

### Callbacks

| Signature |
|---|
| `action-clicked()` |

## `M3ErrorState`

Persistent inline error, offline, or blocked/permission recovery state. Keep recovery actions inline instead of placing them inside timed snackbars. (inherits `Rectangle`)

```slint
M3ErrorState {
    heading: "Could not load data";
    detail: "Check your connection and retry.";
    retry-label: "Retry";
    retry => { root.reload(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.warning` |
| `retry-label` | `in string` | `"Retry"` |
| `blocked` | `in bool` | `false` |

### Callbacks

| Signature |
|---|
| `retry-clicked()` |
| `secondary-clicked()` |

## `M3Banner`

Persistent inline Material 3 banner for important non-blocking messages. (inherits `Rectangle`)

```slint
M3Banner {
    message: "Offline mode is active.";
    action-label: "Reconnect";
    action => { root.reconnect(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `true` |
| `icon` | `in M3Symbol` | `M3Symbol.info` |

### Callbacks

| Signature |
|---|
| `primary-clicked()` |
| `secondary-clicked()` |

## `M3PullToRefresh`

Pull-to-refresh container showing an Expressive loading indicator while `refreshing` is true, plus a non-gesture refresh action button trigger. (inherits `Rectangle`)

```slint
M3PullToRefresh {
    refreshing: root.loading;
    refresh => { root.reload(); }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `refreshing` | `in bool` | `false` |
| `show-button` | `in bool` | `false` |
| `refresh-label` | `in string` | `"Refreshing..."` |
| `action-label` | `in string` | `"Refresh"` |

### Callbacks

| Signature |
|---|
| `refresh-requested()` |
