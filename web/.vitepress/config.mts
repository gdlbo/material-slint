import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'Material Slint',
  description:
    'Material 3 & Material 3 Expressive UI library, pure-Rust HCT dynamic color engine, and Android predictive back gestures for Slint',
  base: '/material-slint/',
  cleanUrls: true,
  lastUpdated: true,

  markdown: {
    languageAlias: {
      slint: 'qml',
      pro: 'ini',
    },
  },

  vite: {
    define: {
      __WASM_BUILD_ID__: JSON.stringify(Date.now().toString(36)),
    },
  },

  themeConfig: {
    darkModeSwitchLabel: 'Theme',

    nav: [
      { text: 'Guide', link: '/guide/getting-started' },
      { text: 'Foundations', link: '/foundations/theme' },
      { text: 'Components', link: '/components/' },
      { text: 'Live Demo', link: '/demo' },
      { text: 'Platform', link: '/guide/android' },
    ],

    sidebar: [
      {
        text: 'Guide',
        collapsed: false,
        items: [
          { text: 'Getting Started', link: '/guide/getting-started' },
          { text: 'Dynamic Color Engine', link: '/guide/color-engine' },
          { text: 'Android Integration', link: '/guide/android' },
          { text: 'Predictive Back', link: '/guide/predictive-back' },
        ],
      },
      {
        text: 'Foundations',
        collapsed: false,
        items: [
          { text: 'Theme & Haptics', link: '/foundations/theme' },
          { text: 'Typography', link: '/foundations/typography' },
          { text: 'Motion, Shape & Elevation', link: '/foundations/motion-shape' },
          { text: 'Adaptive & Density', link: '/foundations/adaptive-density' },
          { text: 'Icons', link: '/foundations/icons' },
        ],
      },
      {
        text: 'Components',
        items: [{ text: 'Overview', link: '/components/' }],
      },
      {
        text: 'Actions',
        collapsed: false,
        items: [
          { text: 'Buttons', link: '/components/buttons' },
          { text: 'Icon Buttons', link: '/components/icon-buttons' },
          { text: 'Floating Action Buttons', link: '/components/fab' },
          { text: 'Split Button', link: '/components/split-button' },
          { text: 'Segmented Control', link: '/components/segmented' },
          { text: 'Base Control', link: '/components/control' },
        ],
      },
      {
        text: 'Selection & Inputs',
        collapsed: false,
        items: [
          { text: 'Switch', link: '/components/switch' },
          { text: 'Checkbox', link: '/components/checkbox' },
          { text: 'Radio', link: '/components/radio' },
          { text: 'Sliders', link: '/components/sliders' },
          { text: 'Chips', link: '/components/chips' },
          { text: 'Text Fields & Search', link: '/components/text-fields' },
          { text: 'Select & Scroll Field', link: '/components/select-scroll-field' },
          { text: 'Date & Time Pickers', link: '/components/pickers' },
        ],
      },
      {
        text: 'Navigation & Layouts',
        collapsed: false,
        items: [
          { text: 'Window & Adaptive Scaffolds', link: '/components/window-scaffold' },
          { text: 'App Bar & Toolbars', link: '/components/app-bar-toolbar' },
          { text: 'Navigation Bar & Rail', link: '/components/navigation-bar-rail' },
          { text: 'Navigation Drawer', link: '/components/drawer' },
          { text: 'Dock & Keep-Alive Pages', link: '/components/dock' },
          { text: 'Tabs', link: '/components/tabs' },
          { text: 'Back Navigation', link: '/components/back-navigation' },
          { text: 'Scroll & Collapsible', link: '/components/scroll-collapsible' },
        ],
      },
      {
        text: 'Containers & Display',
        collapsed: false,
        items: [
          { text: 'Cards', link: '/components/cards' },
          { text: 'List Item & Divider', link: '/components/list-divider' },
          { text: 'Avatar, Badge & Status', link: '/components/avatar-badge-status' },
          { text: 'Carousel', link: '/components/carousel' },
        ],
      },
      {
        text: 'Feedback & Overlays',
        collapsed: false,
        items: [
          { text: 'Dialogs & Modal', link: '/components/dialogs' },
          { text: 'Bottom & Side Sheets', link: '/components/sheets' },
          { text: 'Menus & Overflow', link: '/components/menus' },
          { text: 'Snackbar & Tooltips', link: '/components/snackbar-tooltips' },
          { text: 'Loading & Progress', link: '/components/loading-progress' },
          { text: 'States & Pull-to-Refresh', link: '/components/states' },
        ],
      },
    ],

    search: {
      provider: 'local',
    },

    outline: {
      level: [2, 3],
    },

    socialLinks: [
      { icon: 'github', link: 'https://github.com/gdlbo/material-slint' },
    ],

    editLink: {
      pattern: 'https://github.com/gdlbo/material-slint/edit/master/web/:path',
      text: 'Edit this page on GitHub',
    },
  },
})
