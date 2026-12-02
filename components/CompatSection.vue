<script setup lang="ts">
const { t } = useSite()

// Language-independent status of each cell after the session name.
// yes = supported, tested = supported and tested by hand, no = not supported, na = not available
const status: string[][] = [
  ['yes', 'yes'],
  ['tested', 'na'],
  ['no', 'na'],
  ['no', 'na'],
]

const styles: Record<string, string> = {
  yes: 'bg-accent/15 text-accent-dark dark:text-accent-light',
  tested: 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300',
  no: 'bg-rose-500/10 text-rose-700 dark:text-rose-300',
  na: 'bg-slate-500/10 text-slate-600 dark:text-slate-400',
}
</script>

<template>
  <section id="compat" class="scroll-mt-16 border-y border-slate-200 bg-white/60 py-20 dark:border-white/10 dark:bg-white/[0.02]">
    <div class="mx-auto max-w-6xl px-4">
      <div class="max-w-3xl">
        <span class="eyebrow">X11 · Wayland</span>
        <h2 class="section-title">{{ t.compat.title }}</h2>
        <p class="mt-4 text-slate-600 dark:text-slate-400">{{ t.compat.intro }}</p>
      </div>
      <div class="mt-10 overflow-x-auto rounded-2xl border border-slate-200 bg-white/80 dark:border-white/10 dark:bg-white/[0.03]">
        <table class="w-full min-w-[40rem] text-sm">
          <thead>
            <tr class="border-b border-slate-200 dark:border-white/10">
              <th v-for="h in t.compat.head" :key="h" class="px-5 py-4 text-start text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">{{ h }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(row, r) in t.compat.rows" :key="row[0]" class="border-b border-slate-100 last:border-0 dark:border-white/5">
              <td class="px-5 py-4 font-semibold text-slate-900 dark:text-white">{{ row[0] }}</td>
              <td v-for="c in [1, 2]" :key="c" class="px-5 py-4">
                <span class="inline-block rounded-lg px-3 py-1 text-xs font-medium" :class="styles[status[r][c - 1]]">{{ row[c] }}</span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <p class="mt-5 text-sm text-slate-500 dark:text-slate-400">{{ t.compat.note }}</p>
    </div>
  </section>
</template>
