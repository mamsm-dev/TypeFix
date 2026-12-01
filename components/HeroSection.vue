<script setup lang="ts">
import { REPO_URL } from '~/composables/useSite'
const { t } = useSite()
const base = useRuntimeConfig().app.baseURL
</script>

<template>
  <section id="top" class="relative overflow-hidden">
    <div class="pointer-events-none absolute inset-0 -z-10 bg-[radial-gradient(60%_50%_at_50%_0%,rgba(24,176,176,0.18),transparent)]" />
    <div class="mx-auto grid max-w-6xl items-center gap-10 px-4 py-16 md:grid-cols-2 md:py-24">
      <div>
        <span class="inline-block rounded-full border border-accent/40 bg-accent/10 px-3 py-1 text-xs font-semibold text-accent-dark dark:text-accent-light">
          {{ t.hero.badge }}
        </span>
        <h1 class="mt-5 text-3xl font-bold leading-tight sm:text-4xl lg:text-5xl">{{ t.hero.title }}</h1>
        <p class="mt-5 max-w-xl text-lg text-slate-600 dark:text-slate-300">{{ t.hero.subtitle }}</p>
        <div class="mt-8 flex flex-wrap gap-3">
          <a href="#install" class="btn btn-primary">{{ t.hero.download }}</a>
          <a :href="REPO_URL" class="btn btn-ghost" target="_blank" rel="noopener">{{ t.hero.github }}</a>
        </div>
        <p class="mt-4 text-sm text-slate-500 dark:text-slate-400">{{ t.hero.note }}</p>
      </div>
      <div class="flex flex-col items-center gap-6">
        <img :src="`${base}icon.png`" alt="TypeFix" class="h-40 w-40 drop-shadow-xl sm:h-52 sm:w-52" width="208" height="208" />
        <div class="card flex items-center gap-4 !py-4 text-xl" dir="ltr">
          <span class="kbd">Ctrl</span><span>+</span><span class="kbd">Alt</span><span>+</span><span class="kbd">Space</span>
        </div>
        <div class="card !py-4 text-2xl font-semibold" dir="ltr">{{ t.hero.sample }}</div>
      </div>
    </div>
  </section>
</template>
