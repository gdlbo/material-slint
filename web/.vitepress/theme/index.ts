import type { Theme } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import DemoLink from './DemoLink.vue'
import LiveDemo from './LiveDemo.vue'
import './custom.css'

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('DemoLink', DemoLink)
    app.component('LiveDemo', LiveDemo)
  },
} satisfies Theme
