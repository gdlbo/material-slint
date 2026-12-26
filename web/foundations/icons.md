# Icons

`@material` bundles 34 unmodified Google Material Symbols Rounded SVG icons (Apache-2.0) indexed by the `M3Symbol` enum, plus `M3Icon` and `M3IconTile`

```slint
import { M3Symbol, M3Icon, M3IconTile } from "@material";
```

## `M3Icon`

Renders a tinted `M3Symbol` (or pass a custom SVG/PNG via `icon-source` on components that accept custom icons)

| Name | Type | Default / Notes |
|---|---|---|
| `symbol` | `in M3Symbol` | `M3Symbol.none` |
| `ink` | `in color` | `M3Theme.on-surface` |

```slint
M3Icon {
    width: 24px;
    height: 24px;
    symbol: M3Symbol.settings;
    ink: M3Theme.primary;
}
```

## `M3IconTile`

Square/rounded container holding a centered `M3Icon` — used in list rows, empty states, and section headers

| Name | Type | Default / Notes |
|---|---|---|
| `symbol` | `in M3Symbol` | `M3Symbol.none` |
| `size` | `in length` | `36px` |
| `container` | `in color` | `M3Theme.secondary-container` |
| `ink` | `in color` | `M3Theme.on-secondary-container` |

```slint
M3IconTile {
    symbol: M3Symbol.notifications;
    size: 40px;
}
```

## `M3Symbol` values

`none` plus all 34 bundled icons:

| Category | Symbols |
|---|---|
| Navigation & arrows | `chevron_left`, `chevron_right`, `chevron_down`, `arrow_right`, `menu`, `more_vert`, `close`, `home` |
| Actions | `add`, `edit`, `save`, `trash`, `copy`, `share`, `refresh`, `restore`, `search`, `filter_list`, `swap`, `link` |
| Status & feedback | `check`, `warning`, `info`, `star`, `notifications` |
| Theme & visibility | `sun`, `moon`, `visibility`, `visibility_off` |
| Controls & time | `settings`, `tune`, `list`, `calendar`, `schedule` |
