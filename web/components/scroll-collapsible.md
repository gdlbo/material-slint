# Scroll & Collapsible

Smooth vertical scroll container with Android/Compose `OverScroller` fling physics and eased wheel scrolling, plus animated expander and collapsible titled section

```slint
import { M3ScrollView, M3Expander, M3CollapsibleSection } from "@material";
```

<DemoLink tab="controls" />

## `M3ScrollView`

Vertical scroll view with 1:1 touch drag tracking after an `8px` slop, Android `OverScroller` spline deceleration (`cubic-bezier(0.175, 0.5, 0.35, 1)`) truncated cleanly at edges, `180ms` eased mouse-wheel/trackpad scrolling, nested sheet pull-down handoff, and `M3Motion.reduced-motion` support. (inherits `Rectangle`)

```slint
M3ScrollView {
    smooth-scroll: true;

    VerticalLayout {
        padding: 16px;
        spacing: 12px;
        // scrollable content
    }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `content-x` | `in-out length` | `0px` |
| `content-y` | `in-out length` | `0px` |
| `content-width` | `in length` | `root.width` |
| `content-height` | `in length` | `content.preferred-height` |
| `visible-width` | `out length` | `root.width` |
| `visible-height` | `out length` | `root.height` |
| `interactive` | `in bool` | `true` |
| `smooth-scroll` | `in bool` | `true` |
| `pull-down-enabled` | `in bool` | `false` |
| `horizontal-scrollbar-policy` | `in ScrollBarPolicy` | `always-off` |
| `vertical-scrollbar-policy` | `in ScrollBarPolicy` | `always-off` |

### Callbacks

| Signature |
|---|
| `pull-down-moved(length)` |
| `pull-down-released(float)` |
| `pull-down-cancelled()` |
| `flicked()` |

### Functions

| Signature |
|---|
| `page-scroll(key: string) -> EventResult` |

## `M3Expander`

Collapsible body container: content keeps its final height, anchored to the top and clipped so nothing reflows while animating. (inherits `Rectangle`)

```slint
M3Expander {
    open: root.details-open;
    content-height: details.preferred-height;
    details := Text { text: "Expanded content"; wrap: word-wrap; }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `content-height` | `in length` | `body.preferred-height` |

## `M3CollapsibleSection`

Inherits `M3Card`

```slint
M3CollapsibleSection {
    heading: "Advanced options";
    open <=> root.advanced-open;
    // collapsible children
}
```

<DemoLink tab="controls" />
