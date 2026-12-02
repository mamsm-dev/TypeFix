<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="privacy" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-20">
    <div class="max-w-2xl">
      <span class="eyebrow">Privacy</span>
      <h2 class="section-title">{{ t.privacy.title }}</h2>
    </div>
    <ul class="mt-12 flex flex-wrap justify-center gap-5">
      <li v-for="(item, i) in t.privacy.items" :key="i" class="card card-hover flex w-full gap-4 text-sm leading-relaxed md:w-[calc(50%-0.625rem)]">
        <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-accent/15 text-accent-dark dark:text-accent-light">
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m5 12 5 5 9-10" /></svg>
        </span>
        <span>{{ item }}</span>
      </li>
    </ul>
  </section>
</template>
