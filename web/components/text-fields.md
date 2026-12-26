# Text Fields & Search

Filled and outlined text inputs, multi-line text areas, docked search bars, and expandable search views

```slint
import { TextFieldVariant, M3TextField, M3SearchBar, M3TextArea, M3SearchView } from "@material";
```

<DemoLink tab="inputs" />

## `TextFieldVariant` (enum)

Values: `filled`, `outlined`

## `M3TextField`

Inherits `Rectangle`

```slint
M3TextField {
    label: "Display name";
    text <=> root.name;
    variant: TextFieldVariant.outlined;
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `variant` | `in TextFieldVariant` | `TextFieldVariant.outlined` |
| `error` | `in bool` | `false` |
| `leading-icon` | `in M3Symbol` | `M3Symbol.none` |
| `trailing-icon` | `in M3Symbol` | `M3Symbol.none` |
| `clearable` | `in bool` | `false` |
| `obscure` | `in bool` | `false` |
| `max-length` | `in int` | `0` |
| `enabled` | `in bool` | `true` |
| `clear-label` | `in string` | `"Clear"` |

### Callbacks

| Signature |
|---|
| `edited(string)` |
| `accepted(string)` |
| `trailing-clicked()` |

## `M3SearchBar`

Material 3 full-pill search bar. (inherits `Rectangle`)

```slint
M3SearchBar {
    placeholder: "Search settings";
    text <=> root.query;
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `placeholder` | `in string` | `"Search"` |
| `enabled` | `in bool` | `true` |
| `clear-label` | `in string` | `"Clear search"` |

### Callbacks

| Signature |
|---|
| `edited(string)` |
| `submitted(string)` |

## `M3TextArea`

Multiline Material 3 text area (filled or outlined). (inherits `Rectangle`)

```slint
M3TextArea {
    label: "Notes";
    text <=> root.notes;
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `variant` | `in TextFieldVariant` | `TextFieldVariant.outlined` |
| `error` | `in bool` | `false` |
| `max-length` | `in int` | `0` |
| `area-height` | `in length` | `112px` |
| `enabled` | `in bool` | `true` |

### Callbacks

| Signature |
|---|
| `edited(string)` |

## `M3SearchView`

Expanded Material 3 search view overlay with live suggestions and predictive back. (inherits `Rectangle`)

```slint
M3SearchView {
    open <=> root.search-open;
    query <=> root.query;
    placeholder: "Search docs...";
    // result list children
}
```

<DemoLink tab="inputs" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `back-preview` | `in bool` | `false` |
| `placeholder` | `in string` | `"Search"` |
| `back-label` | `in string` | `"Back"` |
| `clear-label` | `in string` | `"Clear"` |

### Callbacks

| Signature |
|---|
| `edited(string)` |
| `submitted(string)` |
| `suggestion-clicked(int)` |
| `closed()` |
