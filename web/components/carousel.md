# Carousel

Horizontal scrollable card carousel driven by a model of `M3CarouselItem` entries

```slint
import { M3CarouselItem, M3Carousel } from "@material";
```

<DemoLink tab="controls" />

## `M3CarouselItem` (struct)

| Field |
|---|
| `title: string` |
| `subtitle: string` |
| `accent: color` |
| `symbol: M3Symbol` |
| `photo: image` |

## `M3Carousel`

Material 3 Expressive horizontal carousel where the active hero item expands while neighboring items compress into smaller rounded tiles. (inherits `Rectangle`)

```slint
M3Carousel {
    items: [
        { title: "One", subtitle: "First item" },
        { title: "Two", subtitle: "Second item" },
    ];
    chosen(i) => { root.selected = i; }
}
```

<DemoLink tab="controls" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in-out int` | `0` |
| `item-height` | `in length` | `156px` |
| `prev-label` | `in string` | `"Previous"` |
| `next-label` | `in string` | `"Next"` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
