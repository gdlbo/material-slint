# Tabs

Primary and secondary Material 3 tab bars with animated active indicators

```slint
import { M3PrimaryTabs, M3SecondaryTabs } from "@material";
```

<DemoLink tab="surfaces" />

## `M3PrimaryTabs`

Inherits `Rectangle`

```slint
M3PrimaryTabs {
    labels: ["Overview", "Details", "History"];
    current <=> root.tab;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in-out int` | `0` |
| `label` | `in string` | `"Tabs"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |

## `M3SecondaryTabs`

Inherits `Rectangle`

```slint
M3SecondaryTabs {
    labels: ["All", "Active", "Archived"];
    current <=> root.sub-tab;
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in-out int` | `0` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
