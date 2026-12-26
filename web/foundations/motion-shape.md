# Motion, Shape & Elevation

`@material` provides Material 3 Expressive spring durations/curves (`M3Motion`), corner radius tokens (`M3Shape`), and elevation tokens (`M3Elevation`), plus the expressive shape morphing component `M3ExpressiveShape`

```slint
import {
    M3Motion,
    M3Shape,
    M3Elevation,
    M3ShapeKind,
    M3ExpressiveShape,
} from "@material";
```

## `M3Motion`

### Switches

| Name | Type | Default / Notes |
|---|---|---|
| `reduced-motion` | `in-out bool` | `false` (collapses durations to `0ms` and disables continuous animations) |
| `expressive-motion` | `in-out bool` | `true` (`true` uses `spring` for `spatial-easing`; `false` uses `emphasized`) |

### Durations (`out duration`)

| Token | Value |
|---|---|
| `effects-fast` | `150ms` |
| `effects-default` / `effects` | `200ms` |
| `effects-slow` | `300ms` |
| `spatial-fast` | `350ms` |
| `spatial-default` / `spatial` | `500ms` |
| `spatial-slow` | `650ms` |
| `standard` | `200ms` |
| `press` | `45ms` |
| `release` | `150ms` |

### Easing curves (`out easing`)

| Token | Curve |
|---|---|
| `spring` | `cubic-bezier(0.42, 1.67, 0.21, 0.90)` |
| `spring-soft` | `cubic-bezier(0.38, 1.21, 0.22, 1.00)` |
| `spring-slow` | `cubic-bezier(0.39, 1.29, 0.35, 0.98)` |
| `emphasized` | `cubic-bezier(0.05, 0.7, 0.1, 1)` |
| `effects-fast-ease` | `cubic-bezier(0.31, 0.94, 0.34, 1.00)` |
| `standard-ease` / `effects-easing` | `cubic-bezier(0.34, 0.80, 0.34, 1.00)` |
| `effects-slow-ease` | `cubic-bezier(0.34, 0.88, 0.34, 1.00)` |
| `spatial-easing` | `expressive-motion ? spring : emphasized` |

## `M3Shape`

| Token | Value |
|---|---|
| `radius-none` | `0px` |
| `radius-xs` | `4px` |
| `radius-sm` | `8px` |
| `radius-md` | `12px` |
| `radius-lg` | `16px` |
| `radius-lg-increased` | `20px` |
| `radius-group-outer` | `20px` |
| `radius-group-inner` | `4px` |
| `radius-pane` | `20px` |
| `radius-card` | `16px` |
| `radius-xl` | `28px` |
| `radius-xl-increased` | `32px` |
| `radius-xxl` | `48px` |
| `radius-full` | `999px` |

## `M3Elevation`

| Token | Value |
|---|---|
| `level-0` | `0px` |
| `level-1` | `1px` |
| `level-2` | `3px` |
| `level-3` | `6px` |
| `level-4` | `8px` |
| `level-5` | `12px` |

## `M3ExpressiveShape`

Renders decorative Material 3 Expressive geometric silhouettes (pill, arch, diamond, burst, cookie, clover, soft burst, and more) using `M3ShapeKind`

```slint
M3ExpressiveShape {
    width: 64px;
    height: 64px;
    shape: M3ShapeKind.cookie;
    fill: M3Theme.primary-container;
}
```
