<script setup lang="ts">
import { scrollToSection } from '~/utils/scroll'
import { REPO_URL } from '~/composables/useSite'
const { t } = useSite()
</script>

<template>
  <section id="top" class="relative overflow-hidden">
    <div class="pointer-events-none absolute -top-40 left-1/2 -z-10 h-[34rem] w-[34rem] -translate-x-1/2 rounded-full bg-accent/25 blur-[120px]" />
    <div class="pointer-events-none absolute right-0 top-40 -z-10 h-72 w-72 rounded-full bg-accent-light/10 blur-[100px]" />

    <div class="mx-auto grid max-w-6xl items-center gap-14 px-4 pb-20 pt-16 md:grid-cols-[1.1fr_1fr] md:pt-24">
      <div>
        <span class="inline-flex items-center gap-2 rounded-full border border-accent/30 bg-accent/10 px-4 py-1.5 text-xs font-semibold text-accent-dark dark:text-accent-light">
          <span class="h-1.5 w-1.5 rounded-full bg-accent" />
          {{ t.hero.badge }}
        </span>
        <h1 class="mt-6 text-3xl font-extrabold leading-[1.3] sm:text-4xl lg:text-5xl">
          <span class="gradient-text">{{ t.hero.title }}</span>
        </h1>
        <p class="mt-6 max-w-xl text-lg text-slate-600 dark:text-slate-400">{{ t.hero.subtitle }}</p>
        <div class="mt-9 flex flex-wrap gap-3">
          <a href="#install" @click="scrollToSection($event, 'install')" class="btn btn-primary !px-7 !py-3 text-base">{{ t.hero.download }}</a>
          <a :href="REPO_URL" class="btn btn-ghost !px-7 !py-3 text-base" target="_blank" rel="noopener">{{ t.hero.github }}</a>
        </div>
        <p class="mt-5 text-sm text-slate-500 dark:text-slate-500">{{ t.hero.note }}</p>
      </div>

      <div class="relative mx-auto w-full max-w-md" dir="ltr">
        <img :src="`${base}icon.png`" alt="TypeFix" class="float absolute -right-4 -top-14 z-10 h-24 w-24 drop-shadow-2xl sm:-right-8 sm:h-28 sm:w-28" width="112" height="112" />
        <div class="overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-2xl shadow-accent/10 dark:border-white/10 dark:bg-[#0d1b1c]">
          <div class="flex items-center gap-2 border-b border-slate-200 px-4 py-3 dark:border-white/10">
            <span class="h-3 w-3 rounded-full bg-red-400" /><span class="h-3 w-3 rounded-full bg-amber-400" /><span class="h-3 w-3 rounded-full bg-emerald-400" />
            <span class="ms-3 text-xs text-slate-400">notes.txt</span>
          </div>
          <div class="space-y-5 p-6">
            <div>
              <p class="mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">Before</p>
              <p class="font-mono text-2xl"><span class="rounded bg-accent/25 px-1.5 text-slate-800 dark:text-white">sghl</span></p>
            </div>
            <div class="flex items-center gap-3 text-slate-500">
              <span class="kbd">Ctrl</span><span class="kbd">Alt</span><span class="kbd">Space</span>
              <svg viewBox="0 0 24 24" class="ms-auto h-6 w-6 text-accent" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v16M6 14l6 6 6-6" /></svg>
            </div>
            <div>
              <p class="mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">After</p>
              <p class="text-3xl font-bold text-accent-dark dark:text-accent-light" dir="rtl" style="font-family: Vazirmatn, sans-serif">سلام<span class="caret ms-1 inline-block h-7 w-0.5 translate-y-1 bg-accent" /></p>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
