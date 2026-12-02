<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="how" class="scroll-mt-16 border-y border-slate-200 bg-white/60 py-20 dark:border-white/10 dark:bg-white/[0.02]">
    <div class="mx-auto max-w-6xl px-4">
      <div class="max-w-2xl">
        <span class="eyebrow">01 — 03</span>
        <h2 class="section-title">{{ t.how.title }}</h2>
      </div>
      <ol class="relative mt-12 grid gap-6 md:grid-cols-3">
        <li v-for="(step, i) in t.how.steps" :key="i" class="card card-hover relative">
          <span class="flex h-12 w-12 items-center justify-center rounded-full bg-accent text-xl font-bold text-accent-ink shadow-lg shadow-accent/30">{{ i + 1 }}</span>
          <h3 class="mt-5 text-lg font-semibold">{{ step.title }}</h3>
          <p class="mt-2 text-sm leading-relaxed text-slate-600 dark:text-slate-400">{{ step.text }}</p>
        </li>
      </ol>
      <p class="mt-8 flex items-start gap-3 rounded-xl border border-accent/30 bg-accent/10 p-4 text-sm text-slate-700 dark:text-slate-300">
        <svg viewBox="0 0 24 24" class="mt-0.5 h-5 w-5 shrink-0 text-accent" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M12 8h.01M11 12h1v5h1" /></svg>
        <span>{{ t.how.tip }}</span>
      </p>
    </div>
  </section>
</template>
