<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useData, withBase } from 'vitepress'

type TabKey = 'controls' | 'inputs' | 'surfaces' | 'back' | 'theme'
type NavKey = 'adaptive' | 'dock' | 'drawer' | 'short'

const TABS: { key: TabKey; label: string; index: number }[] = [
  { key: 'controls', label: 'Controls', index: 0 },
  { key: 'inputs', label: 'Inputs', index: 1 },
  { key: 'surfaces', label: 'Surfaces', index: 2 },
  { key: 'back', label: 'Back', index: 3 },
  { key: 'theme', label: 'Theme', index: 4 },
]

const NAV_MODES: Record<NavKey, number> = {
  adaptive: 0,
  dock: 1,
  drawer: 2,
  short: 3,
}

interface WasmModule {
  default: () => Promise<unknown>
  start_gallery: (initialTab: number, dark: boolean, navMode: number) => void
  set_gallery_tab: (tab: number) => void
  set_gallery_dark: (dark: boolean) => void
  set_gallery_nav_mode: (mode: number) => void
  set_gallery_touch_mode: (touch: boolean) => void
}

const { isDark } = useData()

const activeTab = ref<TabKey>('controls')
const mobileView = ref(false)
const status = ref<'loading' | 'ready' | 'missing' | 'error'>('loading')
const errorMessage = ref('')

let wasmMod: WasmModule | null = null

const currentTabIndex = computed(
  () => TABS.find((t) => t.key === activeTab.value)?.index ?? 0,
)

function parseInitialParams(): { tab: TabKey; nav: number } {
  if (typeof window === 'undefined') {
    return { tab: 'controls', nav: 0 }
  }
  const params = new URLSearchParams(window.location.search)
  const rawTab = params.get('tab') as TabKey | null
  const tab: TabKey = TABS.some((t) => t.key === rawTab) ? (rawTab as TabKey) : 'controls'
  const rawNav = params.get('nav') as NavKey | null
  const nav = rawNav && rawNav in NAV_MODES ? NAV_MODES[rawNav] : 0
  return { tab, nav }
}

function selectTab(tab: TabKey) {
  activeTab.value = tab
  const idx = TABS.find((t) => t.key === tab)?.index ?? 0
  if (wasmMod && status.value === 'ready') {
    wasmMod.set_gallery_tab(idx)
  }
  if (typeof window !== 'undefined') {
    const url = new URL(window.location.href)
    url.searchParams.set('tab', tab)
    window.history.replaceState({}, '', url.toString())
  }
}

function setViewport(mobile: boolean) {
  mobileView.value = mobile
  if (wasmMod && status.value === 'ready') {
    wasmMod.set_gallery_touch_mode(mobile)
  }
  if (typeof window !== 'undefined') {
    window.requestAnimationFrame(() => {
      window.dispatchEvent(new Event('resize'))
    })
  }
}

watch(isDark, (dark) => {
  if (wasmMod && status.value === 'ready') {
    wasmMod.set_gallery_dark(dark)
  }
})

onMounted(async () => {
  const { tab, nav } = parseInitialParams()
  activeTab.value = tab

  try {
    const moduleUrl = withBase('/wasm/material_slint_gallery_wasm.js')
    const mod = (await import(/* @vite-ignore */ moduleUrl)) as WasmModule
    await mod.default()
    wasmMod = mod

    try {
      mod.start_gallery(currentTabIndex.value, isDark.value, nav)
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : String(err)
      // winit on wasm32 throws a sentinel exception to unwind into the browser event loop.
      if (!msg.includes('Using exceptions for control flow')) {
        throw err
      }
    }

    status.value = 'ready'
    if (mobileView.value) {
      mod.set_gallery_touch_mode(true)
    }
  } catch (err: unknown) {
    const msg = err instanceof Error ? err.message : String(err)
    if (
      msg.includes('Failed to fetch dynamically imported module') ||
      msg.includes('404') ||
      msg.includes('ENOENT')
    ) {
      status.value = 'missing'
    } else {
      status.value = 'error'
      errorMessage.value = msg
    }
  }
})
</script>

<template>
  <div class="live-demo">
    <div class="live-demo-toolbar">
      <div class="live-demo-tabs" role="tablist" aria-label="Gallery tabs">
        <button
          v-for="tab in TABS"
          :key="tab.key"
          type="button"
          role="tab"
          class="live-demo-tab"
          :class="{ active: activeTab === tab.key }"
          :aria-selected="activeTab === tab.key"
          @click="selectTab(tab.key)"
        >
          {{ tab.label }}
        </button>
      </div>

      <div class="live-demo-viewport" role="group" aria-label="Viewport size">
        <button
          type="button"
          class="live-demo-toggle"
          :class="{ active: !mobileView }"
          @click="setViewport(false)"
        >
          Desktop
        </button>
        <button
          type="button"
          class="live-demo-toggle"
          :class="{ active: mobileView }"
          @click="setViewport(true)"
        >
          Mobile 390px
        </button>
      </div>
    </div>

    <div class="live-demo-stage" :class="{ mobile: mobileView }">
      <div class="live-demo-frame" :class="{ mobile: mobileView }">
        <canvas id="canvas" class="live-demo-canvas"></canvas>

        <div v-if="status !== 'ready'" class="live-demo-overlay">
          <template v-if="status === 'loading'">
            <div class="live-demo-spinner" aria-hidden="true"></div>
            <p class="live-demo-status-title">Loading Live Gallery…</p>
            <p class="live-demo-status-desc">Initializing Material Slint WebAssembly runtime.</p>
          </template>

          <template v-else-if="status === 'missing'">
            <p class="live-demo-status-title">WASM demo bundle not built yet</p>
            <p class="live-demo-status-desc">
              Build it locally with <code>npm run build:wasm</code> inside <code>web/</code>
              (requires <code>wasm-pack</code> and the <code>wasm32-unknown-unknown</code> Rust target).
            </p>
          </template>

          <template v-else>
            <p class="live-demo-status-title">Failed to start Live Gallery</p>
            <p class="live-demo-status-desc">{{ errorMessage }}</p>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>
