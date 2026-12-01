<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="privacy" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-16">
    <h2 class="text-2xl font-bold sm:text-3xl">{{ t.privacy.title }}</h2>
    <ul class="mt-8 grid gap-3 md:grid-cols-2">
      <li v-for="(item, i) in t.privacy.items" :key="i" class="card flex gap-3 text-sm">
        <span class="mt-1 h-2 w-2 shrink-0 rounded-full bg-accent" aria-hidden="true" />
        <span>{{ item }}</span>
      </li>
    </ul>
  </section>
</template>
