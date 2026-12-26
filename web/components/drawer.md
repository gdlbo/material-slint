# Navigation Drawer

Modal swipeable navigation drawer with predictive back support and permanent desktop sidebar drawer

```slint
import { M3NavigationDrawer, M3PermanentDrawer } from "@material";
```

<DemoLink tab="theme" nav="drawer" label="Open with Permanent Drawer" />

## `M3NavigationDrawer`

Modal navigation drawer with scrim, focus trap, Escape/Back dismissal, and Android 14+ predictive-back preview. (inherits `Rectangle`)

```slint
M3NavigationDrawer {
    open <=> root.drawer-open;
    back-preview: root.drawer-open;
    heading: "Navigation";
    destinations: [
        { icon: M3Symbol.home, label: "Home" },
        { icon: M3Symbol.settings, label: "Settings" },
    ];
    current <=> root.page;
    closed => { root.drawer-open = false; }
}
```

<DemoLink tab="theme" nav="drawer" label="Open with Permanent Drawer" />

### Properties

| Name | Type | Default |
|---|---|---|
| `open` | `in bool` | `false` |
| `back-preview` | `in bool` | `false` |
| `selected` | `in int` | `0` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
| `closed()` |

## `M3PermanentDrawer`

Always-visible permanent navigation drawer for large/extra-large windows. (inherits `Rectangle`)

```slint
M3PermanentDrawer {
    heading: "Workspace";
    destinations: [
        { icon: M3Symbol.home, label: "Overview" },
        { icon: M3Symbol.list, label: "Logs" },
    ];
    current <=> root.page;
}
```

<DemoLink tab="theme" nav="drawer" label="Open with Permanent Drawer" />

### Properties

| Name | Type | Default |
|---|---|---|
| `selected` | `in int` | `0` |
| `drawer-width` | `in length` | `260px` |

### Callbacks

| Signature |
|---|
| `chosen(int)` |
