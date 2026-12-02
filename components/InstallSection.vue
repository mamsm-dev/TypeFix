<script setup lang="ts">
import { REPO, REPO_URL } from '~/composables/useSite'

interface Asset {
  name: string
  browser_download_url: string
}

const { t } = useSite()
const tab = ref('deb')
const loading = ref(true)
const failed = ref(false)
const tag = ref('')
const assets = ref<Asset[]>([])

const version = computed(() => tag.value.replace(/^v/, ''))

function match(id: string): Asset | undefined {
  const list = assets.value
  switch (id) {
    case 'deb':
      return list.find((a) => a.name.endsWith('.deb'))
    case 'rpm':
      return list.find((a) => a.name.endsWith('.rpm'))
    case 'arch':
      return list.find((a) => a.name.endsWith('.pkg.tar.zst') && !a.name.startsWith('typefix-debug'))
    default:
      return list.find((a) => a.name.endsWith('.AppImage'))
  }
}

const current = computed(() => t.value.install.tabs.find((x) => x.id === tab.value)!)
const asset = computed(() => match(tab.value))
const command = computed(() => current.value.hint.replaceAll('VERSION', version.value || 'X.Y.Z'))
const copied = ref(false)

async function copyCommand() {
  try {
    await navigator.clipboard.writeText(command.value)
    copied.value = true
    setTimeout(() => (copied.value = false), 1500)
  } catch {}
}

onMounted(async () => {
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: { Accept: 'application/vnd.github+json' },
    })
    if (!res.ok) throw new Error(String(res.status))
    const data = await res.json()
    tag.value = data.tag_name
    assets.value = data.assets
  } catch {
    failed.value = true
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <section id="install" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-20">
    <div class="max-w-2xl">
      <span class="eyebrow">Linux · x86_64</span>
      <h2 class="section-title">{{ t.install.title }}</h2>
      <p class="mt-4 text-slate-600 dark:text-slate-400">{{ t.install.intro }}</p>
    </div>

    <div class="mx-auto mt-10 flex w-fit max-w-full flex-wrap justify-center gap-1 rounded-2xl border border-slate-200 bg-white/70 p-1.5 dark:border-white/10 dark:bg-white/5" role="tablist">
      <button
        v-for="item in t.install.tabs"
        :key="item.id"
        type="button"
        role="tab"
        :aria-selected="tab === item.id"
        class="rounded-xl px-4 py-2 text-sm font-semibold transition"
        :class="tab === item.id ? 'bg-accent text-accent-ink shadow' : 'text-slate-600 hover:text-accent-dark dark:text-slate-300 dark:hover:text-accent-light'"
        @click="tab = item.id"
      >
        {{ item.label }}
      </button>
    </div>

    <div class="mt-5 grid gap-5 lg:grid-cols-[1fr_1.2fr]">
      <div class="card flex flex-col justify-between">
        <div>
          <p class="text-sm text-slate-500 dark:text-slate-400">
            {{ t.install.latest }}
            <strong v-if="tag" class="ms-1 rounded-md bg-accent/15 px-2 py-0.5 text-accent-dark dark:text-accent-light" dir="ltr">{{ tag }}</strong>
            <span v-else-if="loading" class="ms-1">{{ t.install.loading }}</span>
          </p>
          <p class="mt-4 text-sm leading-relaxed">{{ t.install.verify }}</p>
          <p class="mt-3 text-sm leading-relaxed text-slate-600 dark:text-slate-400">{{ t.install.portals }}</p>
        </div>
        <div class="mt-6">
          <a v-if="asset" :href="asset.browser_download_url" class="btn btn-primary w-full" dir="ltr">{{ t.install.download }} · {{ asset.name }}</a>
          <a v-else :href="`${REPO_URL}/releases/latest`" class="btn btn-primary w-full" target="_blank" rel="noopener">{{ t.install.fallback }}</a>
        </div>
      </div>

      <div class="overflow-hidden rounded-2xl border border-slate-800 bg-[#0b1214] shadow-xl" dir="ltr">
        <div class="flex items-center gap-2 border-b border-white/10 px-4 py-3">
          <span class="h-3 w-3 rounded-full bg-red-400" /><span class="h-3 w-3 rounded-full bg-amber-400" /><span class="h-3 w-3 rounded-full bg-emerald-400" />
          <span class="ms-3 text-xs text-slate-500">terminal</span>
          <button
            type="button"
            class="ms-auto inline-flex items-center gap-1.5 rounded-lg border border-white/10 px-2.5 py-1 text-xs text-slate-300 transition hover:border-accent hover:text-accent-light"
            :aria-label="copied ? 'Copied' : 'Copy command'"
            @click="copyCommand"
          >
            <svg v-if="!copied" viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2" /><path d="M5 15V5a2 2 0 0 1 2-2h10" /></svg>
            <svg v-else viewBox="0 0 24 24" class="h-3.5 w-3.5 text-accent" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m5 12 5 5 9-10" /></svg>
            <span>{{ copied ? 'Copied' : 'Copy' }}</span>
          </button>
        </div>
        <pre class="whitespace-pre-wrap break-all p-5 text-sm leading-relaxed text-slate-100"><code><span class="select-none text-accent">$ </span>{{ command }}</code></pre>
      </div>
    </div>
  </section>
</template>
