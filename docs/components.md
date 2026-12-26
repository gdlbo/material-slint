# Component & Token Catalog

Everything below is exported from `@material` (`crates/material-slint-build/ui/index.slint`).

## Globals & Design Tokens

| Global | Purpose |
|---|---|
| `M3Theme` | Light / Dark / System mode (`mode`, `system-dark`, `is-dark`, `apply-mode(int)`), Material You 40-color palette (`system-accents`, `use-system-colors`, `dynamic-low-chroma`, `dynamic-available`, `dynamic`), overridable `brand-*` roles, full surface/container/fixed/semantic color roles |
| `M3Motion` | Official 6-token M3 Expressive motion scheme (`effects-fast: 150ms`, `effects-default: 200ms`, `effects-slow: 300ms`, `spatial-fast: 350ms`, `spatial-default: 500ms`, `spatial-slow: 650ms`), official cubic-bezier spring equivalents (`spring`, `spring-soft`, `spring-slow`, `effects-fast-ease`, `standard-ease`, `effects-slow-ease`), `expressive-motion`, `reduced-motion` |
| `M3Type` | Full 15-role M3 type scale (`display/headline/title/body/label` × `large/medium/small`), M3 `1.5.0` `*-emphasized-weight` tokens, `code-small`, `code-family`, and `font-scale` |
| `M3Shape` | M3 `1.5.0` corner scale (`radius-none`, `radius-xs`, `radius-sm`, `radius-md`, `radius-lg`, `radius-lg-increased`, `radius-group-outer`, `radius-group-inner`, `radius-pane`, `radius-card`, `radius-xl`, `radius-xl-increased`, `radius-xxl`, `radius-full`) |
| `M3Elevation` | M3 `1.5.0` elevation scale (`level-0: 0px`, `level-1: 1px`, `level-2: 3px`, `level-3: 6px`, `level-4: 8px`, `level-5: 12px`) |
| `M3Density` | `touch-mode` (`false` = compact desktop, `true` = 48dp Android targets), `control-height`, `compact-height`, `row-height`, `field-height`, `icon-button-size`, `gap-xs/sm/md/lg/xl` |
| `M3Adaptive` | `width-class(length) -> M3WidthClass`, `height-class(length) -> M3HeightClass`, `is-compact(length)`, `is-expanded(length)` |
| `M3Haptics` | `callback perform(int)` semantic haptic bridge (kinds `0..6`) |
| `M3BackGesture` | Predictive back state (`active`, `committing`, `progress`, `exit-progress`, `style: M3BackStyle`, `touch-y`, `start-touch-y`, `edge`, `dir`, `eased`, `y-delta`, `vertical-shift`, `shrink-ratio`, `corner-radius`, `scrim-opacity`) |

Typography convenience components: `M3Display`, `M3Headline`, `M3Title`, `M3Label`, `M3Body` (each supports `emphasized: bool`), and `M3Code`.

## Icons (`M3Icon`, `M3IconTile`, `M3Symbol`)

- **34 unmodified Google Material Symbols Rounded 24dp SVGs (Apache-2.0):**
  `sun`, `moon`, `tune`, `list`, `refresh`, `check`, `warning`, `save`, `restore`, `chevron_left`, `chevron_right`, `chevron_down`, `trash`, `info`, `link`, `settings`, `copy`, `swap`, `arrow_right`, `add`, `close`, `menu`, `more_vert`, `search`, `home`, `star`, `edit`, `share`, `notifications`, `visibility`, `visibility_off`, `filter_list`, `calendar`, `schedule`
- **Custom image override:** Pass `source: @image-url("...")` to `M3Icon` or `M3IconTile` (or `icon-source` / `custom-icon` on components).

## Actions

| Component | Key Properties / Variants | Callbacks |
|---|---|---|
| `M3Control` | Base surface with ripple, state layer, focus ring, long-press suppression, keyboard `Space`/`Return` activation | `clicked()`, `navigation-key(string) -> EventResult` |
| `M3Button` | `label`, `icon`, `icon-source`, `variant` (`filled`, `tonal`, `elevated`, `outlined`, `text`, `danger`), `shape` (`standalone`, `leading`, `middle`, `trailing`), `size` (`auto`, `xs`, `sm`, `md`, `lg`, `xl`), `square`, `fill`, `control-height` | `clicked()` |
| `M3ButtonGroup` | `options: [string]`, `selected`, `selected-variant`, `unselected-variant`, `size`, `enabled` | `chosen(int)` |
| `M3ToggleButton` | Stateful Expressive toggle button (`label`, `icon`, `checked`, `variant`, `size`) morphing rounded-square <-> full pill | `toggled(bool)` |
| `M3IconButton` | `icon`, `icon-source`, `label`, `variant` (`standard`, `filled`, `tonal`, `outlined`), `width-variant` (`narrow`, `default-width`, `wide`), `size` | `clicked()` |
| `M3IconToggleButton` | Stateful Expressive toggle icon button (`icon`, `checked-icon`, `checked`, `variant`, `width-variant`, `size`) morphing circle <-> rounded square | `toggled(bool)` |
| `M3ExpressiveShape` | Geometric silhouette container inspired by `MaterialShapes` (`kind: M3ShapeKind`: `circle`, `square`, `pill`, `oval`, `diamond`, `pentagon`, `gem`, `sunny`, `soft-burst`, `cookie-4/6/7/9/12`, `flower`, `arch`) | — |
| `M3SplitButton` | `label`, `icon`, `items: [M3MenuItem]`, `variant`, `enabled`, `control-height`, `menu-width`, `menu-label` | `primary-clicked()`, `item-clicked(int)` |
| `M3Fab` | `icon`, `icon-source`, `label`, `size` (`small`, `standard`, `medium`, `large`), `tone` (`surface`, `primary`, `secondary`, `tertiary`) | `clicked()` |
| `M3ExtendedFab` | `icon`, `icon-source`, `label`, `expanded`, `size` (`small`/`standard`: `56px`, `medium`: `80px`, `large`: `96px`), `tone` | `clicked()` |
| `M3FabMenu` | `in-out open`, `enabled`, `items: [M3FabMenuItem]`, `icon`, `label`, `tone` (expands 2–6 pill items upward with 45° icon rotation and Escape dismissal) | `item-clicked(int)` |

## Inputs, Pickers & Selection

| Component | Key Properties / Variants | Callbacks |
|---|---|---|
| `M3TextField` | `variant` (`filled`, `outlined`), `label`, `in-out text`, `placeholder`, `supporting-text`, `error`, `error-text`, `leading-icon`, `trailing-icon`, `clearable`, `obscure`, `max-length`, `enabled` | `edited(string)`, `accepted(string)`, `trailing-clicked()` |
| `M3TextArea` | Multiline `filled`/`outlined` field with `area-height`, `max-length`, `error`/`error-text` | `edited(string)` |
| `M3SearchBar` | `in-out query`, `placeholder`, `enabled`, `clear-label` | `edited(string)`, `submitted(string)` |
| `M3SearchView` | Full expanded search overlay with `open`, `back-preview`, `suggestions: [string]` | `edited(string)`, `submitted(string)`, `suggestion-clicked(int)`, `closed()` |
| `M3Window` | Root `Window` preset wired to `M3Theme.surface`, `M3Type.body-medium`, initial `Palette.color-scheme` sync, and `disable-hover: bool` | — |
| `M3Modal` | Low-level modal scrim backdrop (`open`, `dismissible`, animated opacity, centers `@children`) | `clicked()` |
| `M3Avatar` | Photo, icon, or initials monogram inside a circle or any `M3ShapeKind` silhouette (`photo`, `symbol`, `initials`, `size`, `container`, `ink`, `shape`) | — |
| `M3DatePicker` / `M3DatePickerPopup` | Calendar grid picker with leap-year math, month navigation, `year`/`month`/`day`; popup wrapper adds `.show()`/`.close()` and Escape dismissal | `confirmed(int, int, int)`, `cancelled()` |
| `M3TimePicker` / `M3TimePickerPopup` | Hour/minute stepper picker with `use-24h` toggle and AM/PM buttons; popup wrapper adds `.show()`/`.close()` and Escape dismissal | `confirmed(int, int)`, `cancelled()` |
| `M3ScrollField` | Expressive numeric scroll field (`label`, `unit`, `minimum`, `maximum`, `in-out value`, `step`, `looping`, `size: ScrollFieldSize`, `enabled`) with mouse-wheel, chevron, and keyboard navigation | `changed(int)` |
| `M3Switch` / `M3SwitchRow` | `checked`, `label`, `description` (on row), Expressive thumb morph (24 -> 28px), haptics | `clicked()`, `toggled(bool)` |
| `M3Checkbox` / `M3CheckboxTile` | `label`, `description` (tile), `checked`, `indeterminate` (tri-state), `enabled`, haptics | `toggled(bool)` |
| `M3RadioButton` / `M3RadioGroup` / `M3RadioTile` | `options: [string]`, `selected`, `horizontal`, `description` (tile), `enabled` | `chosen(int)` / `chosen()` |
| `M3Slider` | `label`, `unit`, `minimum`, `maximum`, `value`, `enabled` (emits haptic tick for discrete ranges) | `changed(int)`, `released(int)` |
| `M3CenteredSlider` | Bipolar slider expanding active track from `center` (`minimum`, `maximum`, `center`, `value`, `enabled`) | `changed(int)`, `released(int)` |
| `M3VerticalSlider` | Vertical orientation slider (`minimum`, `maximum`, `value`, `enabled`) | `changed(int)`, `released(int)` |
| `M3RangeSlider` | `label`, `unit`, `minimum`, `maximum`, `low`, `high`, `enabled` (two independent focus stops) | `released(int, int)` |
| `M3Segmented` | `options: [string]`, `selected`, `enabled` (active segment morphs into full pill) | `chosen(int)` |
| `M3Select` | `label`, `model: [string]`, `current-index`, `placeholder` (exposed dropdown with keyboard navigation) | `chosen(int)` |
| `M3FilterChip` / `M3ToggleChip` | `label`, `checked` (spring radius + animated checkmark) | `toggled(bool)` / `clicked()` |
| `M3AssistChip` / `M3SuggestionChip` | `label`, `icon` (assist) | `clicked()` |
| `M3InputChip` | `label`, `icon`, `selected`, `dismiss-label` | `clicked()`, `dismissed()` |

## Navigation, Dock & App Bars

| Component | Key Properties / Variants | Callbacks |
|---|---|---|
| `M3TopAppBar` | `title`, `subtitle`, `variant` (`small`, `center-aligned`, `medium`, `large`), `navigation-icon`, `navigation-label`, `scrolled`, `top-inset`, trailing `@children` | `navigation-clicked()` |
| `M3FloatingToolbar` / `M3VerticalFloatingToolbar` | Expressive `64px` horizontal and vertical floating pill toolbars (`vibrant`, `@children`) | — |
| `M3DockedToolbar` | Full-width docked bottom toolbar (`vibrant`, `insets`, `@children`) | — |
| `M3Dock` | Expressive floating/docked navigation dock (`destinations`, `selected`, `floating`, `vibrant`, `insets`) | `chosen(int)` |
| `M3KeepAlivePage` | Keeps inactive/older pages mounted to preserve scroll & input state across dock/bar/rail switches, with predictive back | — |
| `M3NavigationBar` | `destinations: [M3NavDestination]` (supports `badge-count` and `badge-dot`), `selected`, `insets` | `chosen(int)` |
| `M3ShortNavigationBar` | Compact horizontal bar (`52px` + bottom inset) for short/landscape viewports (`destinations`, `selected`, `insets`) | `chosen(int)` |
| `M3NavigationRail` | `destinations: [M3NavDestination]`, `selected`, `expanded`, `header-title`, `header-symbol`, `header-icon`, insets | `chosen(int)` |
| `M3NavigationDrawer` | Modal drawer (`open`, `back-preview`, `insets`, `heading`, `subtitle`, `destinations`, `selected`) | `chosen(int)`, `closed()` |
| `M3PermanentDrawer` | Always-visible side drawer for Large/ExtraLarge windows (`heading`, `subtitle`, `section-label`, `destinations`, `drawer-width`) | `chosen(int)` |
| `M3PrimaryTabs` / `M3SecondaryTabs` | `tabs: [M3NavDestination]` / `options: [string]`, `in-out selected` | `chosen(int)` |
| `M3Carousel` | Expressive horizontal carousel (`items: [M3CarouselItem]`, `in-out selected`, `item-height`) | `chosen(int)` |
| `M3Badge` | `count`, `dot`, `max-count` (default `99`), `container`, `ink` | — |

## Containment, Menus & Overlays

| Component | Key Properties / Variants | Callbacks |
|---|---|---|
| `M3Card` / `M3InteractiveCard` | `variant` (`filled`: `surface-container-highest`, `elevated`, `outlined`); interactive card adds `selected`, `label`, ripple, focus ring, and disabled state | `clicked()` (interactive) |
| `M3ListItem` | `overline`, `label`, `supporting`, `value`, `icon`, `icon-source`, `avatar-text`, `avatar-photo`, `selected`, `destructive`, `chevron`, `expandable`, `expanded`, `first`, `last` (grouped Expressive radii) | `clicked()` |
| `M3Divider` | `vertical`, `inset-start`, `inset-end` | — |
| `M3Expander` / `M3CollapsibleSection` | `open` / `in-out expanded`, `heading`, `summary` | — |
| `M3ScrollView` | Smooth `OverScroller` spline fling + `180ms` eased wheel scroll (`smooth-scroll`, `interactive`, `pull-down-enabled`, `in-out content-y`, `content-height`, `out visible-width`, `page-scroll`) | `pull-down-moved(length)`, `pull-down-released(float)`, `pull-down-cancelled()`, `flicked()` |
| `M3Sheet` / `M3StandardSheet` | Modal bottom sheet (drag/fling/predictive-back, dirty-dismiss guard via `dismissible: false` + `dismiss-blocked()`) and non-modal persistent sheet (`expanded`, `peek-height`, `expanded-height`) | `closed()`, `dismiss-blocked()` (modal) |
| `M3SideSheet` / `M3StandardSideSheet` | Modal right-edge sheet (predictive back) and non-modal docked inline supporting pane (`panel-width`) | `closed()` |
| `M3RadioSheet` | `open`, `back-preview`, `insets`, `heading`, `subtitle`, `options`, `selected`, `default-index`, `default-badge` | `chosen(int)`, `closed()` |
| `M3Dialog` | Centered desktop confirmation dialog with focus trap and Escape dismissal | `cancelled()`, `confirmed()` |
| `M3SheetDialog` | Mobile bottom-sheet confirmation dialog with `back-preview` | `cancelled()`, `confirmed()` |
| `M3FullScreenDialog` | Full-screen dialog with header bar, action button, scrollable body, Escape/Back, `back-preview` | `cancelled()`, `confirmed()` |
| `M3Menu` | Standalone anchored popup menu (`entries: [M3MenuEntry]` with shortcuts & dividers, `show-menu()`, `close-menu()`) | `item-clicked(int)` |
| `M3OverflowMenu` | Three-dot anchor + popup menu (`label`, `items: [M3MenuItem]`, `menu-width`) | `item-clicked(int)` |

## Progress, Feedback & Screen States

| Component | Key Properties / Variants | Callbacks |
|---|---|---|
| `M3LoadingIndicator` | `contained`, `ink`, `container`, `speed`, `label` (7-shape Expressive morphing silhouette; defaults `ink` to `on-primary-container` when contained) | — |
| `M3ContainedLoadingIndicator` | Preset contained `M3LoadingIndicator` (`primary-container` circle + `on-primary-container` morphing shape) | — |
| `M3WavyProgress` | `indeterminate`, `progress`, `ink`, `track`, `label` (Expressive linear sine-wave bar) | — |
| `M3CircularWavyProgress` | `indeterminate`, `progress`, `ink`, `track`, `stroke-width`, `waves`, `label` (Expressive circular wavy ring) | — |
| `M3LinearProgress` | `indeterminate`, `progress`, `ink`, `track`, `label` (with stop indicator dot) | — |
| `M3CircularProgress` | `indeterminate`, `progress`, `ink`, `track`, `stroke-width`, `label` | — |
| `M3DelayedLoader` | `active`, `delay` (`200ms`), `min-show` (`350ms`), `contained`, `label`, `out shown` (anti-flash delayed loader) | — |
| `M3PullToRefresh` | `refreshing`, `refresh-label` | `refresh-requested()` |
| `M3Banner` | `open`, `icon`, `message`, `primary-label`, `secondary-label` | `primary-clicked()`, `secondary-clicked()` |
| `M3Skeleton` | Subtle tonal pulse placeholder (static when `reduced-motion` is true) | — |
| `M3EmptyState` | `icon`, `heading`, `description`, `action-label` | `action-clicked()` |
| `M3ErrorState` | `icon`, `heading`, `description`, `retry-label`, `secondary-label`, `blocked` (switches `error-container` to `warning-container` for missing permissions/blocks) | `retry-clicked()`, `secondary-clicked()` |
| `M3Snackbar` | `action-label`, `has-close-button`, `close-label`, `out showing`, functions `show-message(string, bool)` and `dismiss()` (keyboard-focusable action button) | `action()` |
| `M3Tooltip` / `M3RichTooltip` | Plain hover tooltip and rich tooltip card (`heading`, `text`, `action-label`, `open`) | `action-clicked()` (rich) |
| `M3StatusPill` / `M3StatusBar` | `tone` (`neutral`, `info`, `success`, `warning`, `error`), status & metadata strings | `clicked()` (pill) |

## Predictive Back Primitives

| Component | Purpose |
|---|---|
| `M3NavigationSuiteScaffold` | Adaptive shell automatically switching `M3NavigationBar`/`M3Dock` (compact), `M3NavigationRail` (medium/expanded), and `M3PermanentDrawer` (large/extra-large) | `chosen(int)` |
| `M3MasterPane` / `M3DetailPane` / `M3SupportingPane` | Canonical list-detail and supporting-pane wrappers (`two-pane`, `detail-open`, `back-preview` on compact detail, animated `pane-width` supporting pane) | — |
| `M3BackHost` | Root state machine driving `M3BackGesture` (`start-back-gesture(-at)`, `update-back-gesture(-at)`, `cancel-back-gesture`, `commit-back`), 180 ms cubic ease-out settle timer, 300 ms debounce, and Android `<13` `Key.Back` capture |
| `M3BackStyle` | Enum selecting predictive back feel: `material`, `android-v2` (default, with vertical touch-Y drift), `slide` |
| `M3TransitionKind` | Enum selecting stack transition preset: `fade-through`, `shared-axis-x`, `shared-axis-y`, `slide`, `none` |
| `M3TabPage` | Top-level destination page with spatial fade-through and live predictive-back slide / `vertical-shift` / `corner-radius` / shadow preview + underlay reveal |
| `M3SubScreen` | List-to-detail sub-screen with header, back button, scroll body, and live predictive-back preview |
| `M3StackTransition` | Configurable stack container combining `M3TransitionKind` enter/exit animations with live predictive-back `vertical-shift`, `corner-radius`, shadow, and underlay dimming scrim |
