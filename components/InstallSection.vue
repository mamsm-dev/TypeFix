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
  <section id="install" class="mx-auto max-w-6xl scroll-mt-16 px-4 py-16">
    <h2 class="text-2xl font-bold sm:text-3xl">{{ t.install.title }}</h2>
    <p class="mt-3 max-w-2xl text-slate-600 dark:text-slate-300">{{ t.install.intro }}</p>

    <div class="mt-8 flex flex-wrap gap-2" role="tablist">
      <button
        v-for="item in t.install.tabs"
        :key="item.id"
        type="button"
        role="tab"
        :aria-selected="tab === item.id"
        class="btn !py-2"
        :class="tab === item.id ? 'btn-primary' : 'btn-ghost'"
        @click="tab = item.id"
      >
        {{ item.label }}
      </button>
    </div>

    <div class="card mt-4">
      <p class="text-sm text-slate-500 dark:text-slate-400">
        {{ t.install.latest }}:
        <strong v-if="tag">{{ tag }}</strong>
        <span v-else-if="loading">{{ t.install.loading }}</span>
      </p>
      <div class="mt-4 flex flex-wrap items-center gap-3">
        <a v-if="asset" :href="asset.browser_download_url" class="btn btn-primary">{{ t.install.download }} · {{ asset.name }}</a>
        <a v-else :href="`${REPO_URL}/releases/latest`" class="btn btn-primary" target="_blank" rel="noopener">{{ t.install.fallback }}</a>
      </div>
      <pre class="mt-4 overflow-x-auto rounded-lg bg-slate-900 p-4 text-sm text-slate-100" dir="ltr"><code>{{ command }}</code></pre>
      <p class="mt-4 text-sm text-slate-600 dark:text-slate-300">{{ t.install.verify }}</p>
      <p class="mt-2 text-sm text-slate-600 dark:text-slate-300">{{ t.install.portals }}</p>
    </div>
  </section>
</template>
