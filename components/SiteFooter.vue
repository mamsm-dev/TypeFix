<script setup lang="ts">
import { REPO_URL } from '~/composables/useSite'
const { t } = useSite()
const base = useRuntimeConfig().app.baseURL
</script>

<template>
  <footer class="border-t border-slate-200 bg-white/60 py-10 text-sm text-slate-500 dark:border-white/10 dark:bg-white/[0.02] dark:text-slate-400">
    <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-4">
      <span class="flex items-center gap-3">
        <img :src="`${base}favicon.png`" alt="" class="h-7 w-7 rounded-lg" width="28" height="28" />
        <span>TypeFix · {{ t.footer.license }}</span>
      </span>
      <span class="flex flex-wrap gap-5">
        <a :href="`${REPO_URL}/blob/main/CHANGELOG.md`" class="hover:text-accent-dark dark:hover:text-accent-light" target="_blank" rel="noopener">{{ t.footer.changelog }}</a>
        <a :href="`${REPO_URL}/issues`" class="hover:text-accent-dark dark:hover:text-accent-light" target="_blank" rel="noopener">{{ t.footer.issues }}</a>
        <a :href="REPO_URL" class="hover:text-accent-dark dark:hover:text-accent-light" target="_blank" rel="noopener">GitHub</a>
      </span>
    </div>
  </footer>
</template>
