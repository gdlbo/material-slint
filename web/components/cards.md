# Cards

Filled, elevated, and outlined containers plus an interactive clickable/selectable card

```slint
import { CardVariant, M3Card, M3InteractiveCard } from "@material";
```

<DemoLink tab="surfaces" />

## `CardVariant` (enum)

Values: `filled`, `elevated`, `outlined`

## `M3Card`

Inherits `Rectangle`

```slint
M3Card {
    variant: CardVariant.elevated;
    VerticalLayout {
        padding: 16px;
        M3Title { text: "Summary"; }
        M3Body { text: "Card body content."; }
    }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `variant` | `in CardVariant` | `CardVariant.filled` |

## `M3InteractiveCard`

Clickable / selectable Material 3 card with state layer, ripple, focus ring, and disabled state. (inherits `M3Control`)

```slint
M3InteractiveCard {
    label: "Profile A";
    selected: root.profile == 0;
    clicked => { root.profile = 0; }
}
```

<DemoLink tab="surfaces" />

### Properties

| Name | Type | Default |
|---|---|---|
| `variant` | `in CardVariant` | `CardVariant.filled` |
| `selected` | `in bool` | `false` |
