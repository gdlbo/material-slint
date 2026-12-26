# Adaptive & Density

`M3Adaptive` classifies window dimensions into Material 3 window size classes (`M3WidthClass`, `M3HeightClass`), while `M3Density` switches control sizing between compact desktop layouts and 48dp Android touch targets

```slint
import { M3Adaptive, M3WidthClass, M3HeightClass, M3Density } from "@material";
export { M3Density }
```

## `M3Adaptive`

### Enums

| Enum | Values |
|---|---|
| `M3WidthClass` | `compact`, `medium`, `expanded`, `large`, `extra-large` |
| `M3HeightClass` | `compact`, `medium`, `expanded` |

### Breakpoints

| Width class | Range |
|---|---|
| `compact` | `< 600px` |
| `medium` | `600px..840px` |
| `expanded` | `840px..1200px` |
| `large` | `1200px..1600px` |
| `extra-large` | `>= 1600px` |

| Height class | Range |
|---|---|
| `compact` | `< 480px` |
| `medium` | `480px..900px` |
| `expanded` | `>= 900px` |

### Pure functions

| Signature | Notes |
|---|---|
| `pure width-class(width: length) -> M3WidthClass` | Classifies viewport width |
| `pure height-class(height: length) -> M3HeightClass` | Classifies viewport height |
| `pure is-compact(width: length) -> bool` | `true` when `width < 600px` |
| `pure is-expanded(width: length) -> bool` | `true` when `width >= 840px` |

Rust equivalents: `WindowWidthClass::from_width(f32)` and `WindowHeightClass::from_height(f32)`

```slint
private property <bool> show-rail: !M3Adaptive.is-compact(root.width);
```

## `M3Density`

Set `M3Density.touch-mode = true;` on Android during `android_main` initialization; leave `false` on desktop for tighter controls

| Token | Type | Desktop (`touch-mode: false`) | Touch (`touch-mode: true`) |
|---|---|---|---|
| `touch-mode` | `in-out bool` | `false` | `true` |
| `control-height` | `out length` | `34px` | `48px` |
| `compact-height` | `out length` | `30px` | `40px` |
| `row-height` | `out length` | `40px` | `56px` |
| `field-height` | `out length` | `36px` | `48px` |
| `icon-button-size` | `out length` | `36px` | `48px` |
| `gap-xs` | `out length` | `4px` | `4px` |
| `gap-sm` | `out length` | `8px` | `8px` |
| `gap-md` | `out length` | `12px` | `12px` |
| `gap-lg` | `out length` | `16px` | `16px` |
| `gap-xl` | `out length` | `24px` | `24px` |
