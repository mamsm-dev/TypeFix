<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="how" class="scroll-mt-16 bg-slate-50 py-16 dark:bg-white/[0.03]">
    <div class="mx-auto max-w-6xl px-4">
      <h2 class="text-2xl font-bold sm:text-3xl">{{ t.how.title }}</h2>
      <ol class="mt-8 grid gap-4 md:grid-cols-3">
        <li v-for="(step, i) in t.how.steps" :key="i" class="card">
          <span class="text-3xl font-bold text-accent">{{ i + 1 }}</span>
          <h3 class="mt-2 font-semibold">{{ step.title }}</h3>
          <p class="mt-2 text-sm text-slate-600 dark:text-slate-300">{{ step.text }}</p>
        </li>
      </ol>
      <p class="mt-6 text-sm text-slate-500 dark:text-slate-400">{{ t.how.tip }}</p>
    </div>
  </section>
</template>
