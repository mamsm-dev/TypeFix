<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="features" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-16">
    <h2 class="text-2xl font-bold sm:text-3xl">{{ t.features.title }}</h2>
    <div class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <article v-for="(item, i) in t.features.items" :key="i" class="card">
        <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-accent text-sm font-bold text-accent-ink">{{ i + 1 }}</div>
        <h3 class="mt-4 font-semibold">{{ item.title }}</h3>
        <p class="mt-2 text-sm text-slate-600 dark:text-slate-300">{{ item.text }}</p>
      </article>
    </div>
  </section>
</template>
