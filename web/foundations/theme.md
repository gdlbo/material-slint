# Theme & Haptics

`M3Theme`, `M3Haptics`, `M3BackStyle`, and `M3BackGesture` live in `@material` (`theme.slint`). Export `M3Theme` and `M3Haptics` from your root `.slint` file whenever you drive theme modes, dynamic palettes, or native haptics from Rust

```slint
import { M3Theme, M3Haptics, M3BackStyle, M3BackGesture } from "@material";
export { M3Theme, M3Haptics }
```

## `M3Theme`

### Configuration & brand overrides

| Name | Type | Default / Notes |
|---|---|---|
| `mode` | `in-out int` | `0` (`0` = system, `1` = light, `2` = dark) |
| `system-dark` | `in-out bool` | `true` |
| `system-accents` | `in-out [color]` | `[]` (40-color Material You / HCT palette) |
| `use-system-colors` | `in-out bool` | `false` |
| `dynamic-low-chroma` | `in-out bool` | `false` (keeps brand accent roles when dynamic palette is monochrome) |
| `brand-primary-light` | `in-out color` | `#415F91` |
| `brand-on-primary-light` | `in-out color` | `#FFFFFF` |
| `brand-primary-container-light` | `in-out color` | `#D6E3FF` |
| `brand-on-primary-container-light` | `in-out color` | `#001B3E` |
| `brand-primary-dark` | `in-out color` | `#AAC7FF` |
| `brand-on-primary-dark` | `in-out color` | `#0A305F` |
| `brand-primary-container-dark` | `in-out color` | `#284777` |
| `brand-on-primary-container-dark` | `in-out color` | `#D6E3FF` |

### Functions

| Signature | Notes |
|---|---|
| `public function apply-mode(value: int)` | Updates `mode` (`0` system, `1` light, `2` dark) and syncs `Palette.color-scheme` via `is-dark` |

### Resolved color tokens (`out color` / `out bool`)

| Group | Tokens |
|---|---|
| State | `dynamic-available`, `dynamic`, `is-dark` |
| Surfaces | `surface`, `surface-dim`, `surface-bright`, `surface-container-lowest`, `surface-container-low`, `surface-container`, `surface-container-high`, `surface-container-highest`, `surface-tint` |
| Neutrals & focus | `on-surface`, `on-surface-variant`, `outline`, `outline-variant`, `focus-indicator` |
| Primary | `primary`, `on-primary`, `primary-container`, `on-primary-container`, `primary-fixed`, `primary-fixed-dim`, `on-primary-fixed`, `on-primary-fixed-variant`, `brand` |
| Secondary | `secondary`, `on-secondary`, `secondary-container`, `on-secondary-container`, `secondary-fixed`, `secondary-fixed-dim`, `on-secondary-fixed`, `on-secondary-fixed-variant` |
| Tertiary | `tertiary`, `on-tertiary`, `tertiary-container`, `on-tertiary-container`, `tertiary-fixed`, `tertiary-fixed-dim`, `on-tertiary-fixed`, `on-tertiary-fixed-variant` |
| Semantic status | `error`, `on-error`, `error-container`, `on-error-container`, `success`, `warning`, `warning-container`, `on-warning-container` |
| Disabled | `disabled-container`, `disabled-content`, `disabled-label` |
| Inverse & scrim | `inverse-surface`, `inverse-on-surface`, `inverse-primary`, `scrim` |

```slint
init => {
    M3Theme.brand-primary-light = #6750A4;
    M3Theme.brand-on-primary-light = #FFFFFF;
    M3Theme.brand-primary-container-light = #EADDFF;
    M3Theme.brand-on-primary-container-light = #21005D;
}
```

## `M3Haptics`

Triggers semantic platform feedback via `M3Haptics.perform(kind: int)`. Wire it to `material_slint::android::perform_haptic` on Android

| Value | Rust `HapticKind` | Android API 34+ constant | Fallback |
|---|---|---|---|
| `0` | `Tick` | `CLOCK_TICK` (throttled `40ms`) | `CLOCK_TICK` |
| `1` | `Confirm` | `CONFIRM` (API 30+) | `KEYBOARD_TAP` |
| `2` | `Segment` | `SEGMENT_TICK` (throttled `40ms`) | `CLOCK_TICK` |
| `3` | `ToggleOn` | `TOGGLE_ON` | `CLOCK_TICK` |
| `4` | `ToggleOff` | `TOGGLE_OFF` | `CLOCK_TICK` |
| `5` | `Reject` | `REJECT` (API 30+) | `LONG_PRESS` |
| `6` | `GestureThreshold` | `GESTURE_THRESHOLD_ACTIVATE` | `GESTURE_START` (API 30+) / `CLOCK_TICK` |

## `M3BackStyle`

Enum selecting predictive back animation geometry:

- `M3BackStyle.material` — balanced rounding (`28px`), `8%` shrink, `0.22` scrim, vertical shift
- `M3BackStyle.android-v2` — default; `32px` rounding, `10%` shrink, `0.22` scrim, vertical shift
- `M3BackStyle.slide` — horizontal slide (`24px` corners, no shrink or vertical shift, `0.12` scrim)

## `M3BackGesture`

Global reactive state updated by `M3BackHost` during predictive back swipes:

| Name | Type | Default / Notes |
|---|---|---|
| `active` | `in-out bool` | `false` |
| `committing` | `in-out bool` | `false` |
| `progress` | `in-out float` | `0` (`0..1`) |
| `exit-progress` | `in-out float` | `0` (`0..1`) |
| `style` | `in-out M3BackStyle` | `M3BackStyle.android-v2` |
| `touch-y` | `in-out float` | `0.5` |
| `start-touch-y` | `in-out float` | `0.5` |
| `edge` | `in-out int` | `0` (`0` = left edge, `1` = right edge) |
| `dir` | `out float` | `1` for left edge, `-1` for right edge |
| `eased` | `out float` | Quadratic ease-out of `progress` |
| `y-delta` | `out float` | Clamped vertical delta (`-0.5..0.5`) |
| `vertical-shift` | `out length` | `0px` for `slide`, else `y-delta * 48px * eased` |
| `shrink-ratio` | `out float` | `0` for `slide`, `0.08 * eased` (`material`), `0.10 * eased` (`android-v2`) |
| `corner-radius` | `out length` | `24px`, `28px`, or `32px` scaled by `eased` |
| `scrim-opacity` | `out float` | Fades from `0.22` (or `0.12` for `slide`) down to `0` |
