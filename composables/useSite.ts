import { messages, type Lang } from '~/utils/messages'

export const REPO = 'mamsm-dev/TypeFix'
export const REPO_URL = `https://github.com/${REPO}`

export function useSite() {
  const lang = useState<Lang>('lang', () => 'en')
  const dark = useState<boolean>('dark', () => false)
  const t = computed(() => messages[lang.value])
  const isFa = computed(() => lang.value === 'fa')

  useHead({
    htmlAttrs: { lang: lang, dir: computed(() => (lang.value === 'fa' ? 'rtl' : 'ltr')) },
  })

  function setLang(next: Lang) {
    lang.value = next
    try {
      localStorage.setItem('typefix-lang', next)
    } catch {}
  }

  function toggleLang() {
    setLang(lang.value === 'fa' ? 'en' : 'fa')
  }

  function applyTheme(next: boolean) {
    dark.value = next
    document.documentElement.classList.toggle('dark', next)
    try {
      localStorage.setItem('typefix-theme', next ? 'dark' : 'light')
    } catch {}
  }

  function toggleTheme() {
    applyTheme(!dark.value)
  }

  /** Reads saved preferences in the browser (after hydration). */
  function restore() {
    try {
      const savedLang = localStorage.getItem('typefix-lang')
      if (savedLang === 'fa' || savedLang === 'en') {
        lang.value = savedLang
      } else if (navigator.language?.toLowerCase().startsWith('fa')) {
        lang.value = 'fa'
      }
    } catch {}
    dark.value = document.documentElement.classList.contains('dark')
  }

  return { lang, t, isFa, dark, setLang, toggleLang, toggleTheme, restore }
}
