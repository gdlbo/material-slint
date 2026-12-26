# Chips

Filter, toggle, assist, suggestion, and removable input chips

```slint
import { M3FilterChip, M3ToggleChip, M3AssistChip, M3SuggestionChip, M3InputChip } from "@material";
```

<DemoLink tab="inputs" />

## `M3FilterChip`

Inherits `M3Control`

```slint
M3FilterChip {
    label: "Unread";
    selected <=> root.only-unread;
    clicked => { root.only-unread = !root.only-unread; }
}
```

<DemoLink tab="inputs" />

### Callbacks

| Signature |
|---|
| `toggled(bool)` |

## `M3ToggleChip`

Inherits `M3Control`

```slint
M3ToggleChip {
    label: "Invert X";
    checked <=> root.invert-x;
    clicked => { root.invert-x = !root.invert-x; }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `label-size` | `in length` | `M3Type.label-medium` |

## `M3AssistChip`

Inherits `M3Control`

```slint
M3AssistChip {
    label: "Share";
    icon: M3Symbol.share;
    clicked => { root.share(); }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |

## `M3SuggestionChip`

Inherits `M3Control`

```slint
M3SuggestionChip {
    label: "Try dark mode";
    clicked => { M3Theme.apply-mode(2); }
}
```

<DemoLink tab="inputs" />

## `M3InputChip`

Inherits `Rectangle`

```slint
M3InputChip {
    label: "tag: rust";
    removed => { root.remove-tag(); }
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `icon` | `in M3Symbol` | `M3Symbol.none` |
| `selected` | `in bool` | `false` |
| `enabled` | `in bool` | `true` |
| `dismiss-label` | `in string` | `"Remove"` |

### Callbacks

| Signature |
|---|
| `clicked()` |
| `dismissed()` |
