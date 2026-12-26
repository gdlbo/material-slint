# Typography

`M3Type` defines the 15 Material 3 type roles (including emphasized weights), `code-small`, and global `font-scale`. Six convenience text components wrap the roles with matching colors and `emphasized` support

```slint
import {
    M3Type,
    M3Display,
    M3Headline,
    M3Title,
    M3Label,
    M3Body,
    M3Code,
} from "@material";
export { M3Type }
```

## `M3Type`

### Configurable properties

| Name | Type | Default |
|---|---|---|
| `font-scale` | `in-out float` | `1` (wire to Android system `fontScale`) |
| `code-family` | `in-out string` | `"monospace"` (use `material_slint::desktop::default_code_font_family()` on desktop) |

### Type scale (`out length` / `out int`)

| Role | Size (`* font-scale`) | Default weight | Emphasized weight |
|---|---|---|---|
| `display-large` | `48px` | `400` | `600` |
| `display-medium` | `40px` | `400` | `600` |
| `display-small` | `34px` | `700` | `800` |
| `headline-large` | `30px` | `600` | `700` |
| `headline-medium` | `26px` | `600` | `700` |
| `headline-small` | `24px` | `700` | `800` |
| `title-large` | `20px` | `600` | `700` |
| `title-medium` | `16px` | `600` | `700` |
| `title-small` | `14px` | `600` | `700` |
| `body-large` | `16px` | `400` | `500` |
| `body-medium` | `14px` | `400` | `500` |
| `body-small` | `12px` | `400` | `500` |
| `label-large` | `13px` | `600` | `700` |
| `label-medium` | `12px` | `600` | `700` |
| `label-small` | `11px` | `500` | `700` |
| `code-small` | `12px` | — | — |

## Text Components

Each component inherits `Text` (so all standard `text`, `color`, `wrap`, `overflow`, `horizontal-alignment`, and `vertical-alignment` properties apply)

| Component | Extra property | Notes |
|---|---|---|
| `M3Display` | `in property <bool> emphasized: false;` | Large display heading |
| `M3Headline` | `in property <bool> emphasized: false;` | Section or screen headline |
| `M3Title` | `in property <bool> emphasized: false;` | Card, dialog, or toolbar title |
| `M3Label` | `in property <bool> emphasized: false;` | Control or metadata label |
| `M3Body` | `in property <bool> emphasized: false;` | Body copy |
| `M3Code` | — | Monospace text using `M3Type.code-family` and `M3Type.code-small` |

```slint
VerticalLayout {
    spacing: 8px;
    M3Headline { text: "Audio settings"; emphasized: true; }
    M3Title { text: "Output device"; }
    M3Body { text: "Changes apply immediately."; }
    M3Label { text: "Latency"; }
    M3Code { text: "48000 Hz · 256 samples"; }
}
```
