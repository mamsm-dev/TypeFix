<script setup lang="ts">
const { t } = useSite()
</script>

<template>
  <section id="compat" class="scroll-mt-16 bg-slate-50 py-16 dark:bg-white/[0.03]">
    <div class="mx-auto max-w-6xl px-4">
      <h2 class="text-2xl font-bold sm:text-3xl">{{ t.compat.title }}</h2>
      <p class="mt-3 max-w-3xl text-slate-600 dark:text-slate-300">{{ t.compat.intro }}</p>
      <div class="mt-8 overflow-x-auto rounded-2xl border border-slate-200 dark:border-white/10">
        <table class="w-full min-w-[34rem] text-sm">
          <thead class="bg-slate-100 text-start dark:bg-white/5">
            <tr>
              <th v-for="h in t.compat.head" :key="h" class="px-4 py-3 text-start font-semibold">{{ h }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in t.compat.rows" :key="row[0]" class="border-t border-slate-200 dark:border-white/10">
              <td v-for="(cell, i) in row" :key="i" class="px-4 py-3" :class="i === 0 ? 'font-medium' : ''">{{ cell }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <p class="mt-4 text-sm text-slate-500 dark:text-slate-400">{{ t.compat.note }}</p>
    </div>
  </section>
</template>
