<script setup lang="ts">
const { t } = useSite()
const icons = ['keyboard', 'swap', 'sliders', 'palette', 'tray', 'monitor', 'bell', 'shield']
</script>

<template>
  <section id="features" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-20">
    <div class="max-w-2xl">
      <span class="eyebrow">TypeFix</span>
      <h2 class="section-title">{{ t.features.title }}</h2>
    </div>
    <div class="mt-12 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
      <article
        v-for="(item, i) in t.features.items"
        :key="i"
        class="card card-hover"
        :class="i === 0 ? 'lg:col-span-2' : ''"
      >
        <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-accent/15 text-accent-dark dark:text-accent-light">
          <Icon :name="icons[i]" />
        </div>
        <h3 class="mt-5 text-lg font-semibold">{{ item.title }}</h3>
        <p class="mt-2 text-sm leading-relaxed text-slate-600 dark:text-slate-400">{{ item.text }}</p>
      </article>
    </div>
  </section>
</template>
