<script setup lang="ts">
import { computed } from 'vue'
import { withBase } from 'vitepress'

const props = withDefaults(
  defineProps<{
    tab?: 'controls' | 'inputs' | 'surfaces' | 'back' | 'theme'
    nav?: 'adaptive' | 'dock' | 'drawer' | 'short'
    label?: string
  }>(),
  {
    tab: 'controls',
  },
)

const href = computed(() => {
  const params = new URLSearchParams({ tab: props.tab })
  if (props.nav) {
    params.set('nav', props.nav)
  }
  return withBase(`/demo?${params.toString()}`)
})
</script>

<template>
  <p class="demo-link-row">
    <a class="demo-link" :href="href">
      <span>{{ props.label ?? 'Try in Live Demo' }}</span>
      <span class="demo-link-arrow" aria-hidden="true">→</span>
    </a>
  </p>
</template>
