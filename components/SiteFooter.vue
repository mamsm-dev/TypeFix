<script setup lang="ts">
import { REPO_URL } from '~/composables/useSite'
const { t } = useSite()
</script>

<template>
  <footer class="border-t border-slate-200 py-8 text-sm text-slate-500 dark:border-white/10 dark:text-slate-400">
    <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-4">
      <span>TypeFix · {{ t.footer.license }}</span>
      <span class="flex gap-4">
        <a :href="`${REPO_URL}/blob/main/CHANGELOG.md`" class="hover:text-accent" target="_blank" rel="noopener">{{ t.footer.changelog }}</a>
        <a :href="`${REPO_URL}/issues`" class="hover:text-accent" target="_blank" rel="noopener">{{ t.footer.issues }}</a>
        <a :href="REPO_URL" class="hover:text-accent" target="_blank" rel="noopener">GitHub</a>
      </span>
    </div>
  </footer>
</template>
