<script setup lang="ts">
import { scrollToSection } from '~/utils/scroll'
import { REPO_URL } from '~/composables/useSite'
const base = useRuntimeConfig().app.baseURL
const { t, toggleLang, toggleTheme } = useSite()
</script>

<template>
  <header class="sticky top-0 z-30 border-b border-slate-200/70 bg-white/80 backdrop-blur dark:border-white/10 dark:bg-[#0b1516]/80">
    <div class="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-3">
      <a href="#top" @click="scrollToSection($event, 'top')" class="flex items-center gap-2 font-bold">
        <img :src="`${base}favicon.png`" alt="" class="h-8 w-8 rounded-lg" width="32" height="32" />
        <span>TypeFix</span>
      </a>
      <nav class="hidden items-center gap-6 text-sm md:flex">
        <a href="#features" @click="scrollToSection($event, 'features')" class="hover:text-accent">{{ t.nav.features }}</a>
        <a href="#how" @click="scrollToSection($event, 'how')" class="hover:text-accent">{{ t.nav.how }}</a>
        <a href="#install" @click="scrollToSection($event, 'install')" class="hover:text-accent">{{ t.nav.install }}</a>
        <a href="#compat" @click="scrollToSection($event, 'compat')" class="hover:text-accent">{{ t.nav.compat }}</a>
        <a href="#privacy" @click="scrollToSection($event, 'privacy')" class="hover:text-accent">{{ t.nav.privacy }}</a>
      </nav>
      <div class="flex items-center gap-2">
        <button class="btn btn-ghost !px-3 !py-1.5" type="button" @click="toggleLang">{{ t.ui.lang }}</button>
        <button class="btn btn-ghost !px-3 !py-1.5" type="button" :aria-label="t.ui.theme" :title="t.ui.theme" @click="toggleTheme">
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
          </svg>
        </button>
        <a :href="REPO_URL" class="btn btn-primary !py-1.5" target="_blank" rel="noopener">GitHub</a>
      </div>
    </div>
  </header>
</template>
