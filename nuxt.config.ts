// Static site for GitHub Pages (https://mamsm-dev.github.io/TypeFix/).
// NUXT_APP_BASE_URL is set to /TypeFix/ by the deploy workflow.
export default defineNuxtConfig({
  compatibilityDate: '2025-01-01',
  ssr: true,
  modules: ['@nuxtjs/tailwindcss'],
  css: ['~/assets/css/main.css'],
  devtools: { enabled: false },
  app: {
    baseURL: process.env.NUXT_APP_BASE_URL || '/',
    head: {
      htmlAttrs: { lang: 'en' },
      title: 'TypeFix — English ⇄ Persian keyboard layout converter for Linux',
      meta: [
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        {
          name: 'description',
          content:
            'Select text, press a shortcut, and TypeFix converts it between the English and Persian keyboard layouts. For Linux (X11 and KDE Plasma Wayland).',
        },
        { name: 'theme-color', content: '#18B0B0' },
      ],
      link: [
        { rel: 'icon', type: 'image/png', href: (process.env.NUXT_APP_BASE_URL || '/') + 'favicon.png' },
        { rel: 'preconnect', href: 'https://fonts.googleapis.com' },
        { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' },
        {
          rel: 'stylesheet',
          href: 'https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=Vazirmatn:wght@400;500;700&display=swap',
        },
      ],
      // Apply the saved theme before the first paint to avoid a flash.
      script: [
        {
          innerHTML:
            "try{var t=localStorage.getItem('typefix-theme');var d=t?t==='dark':window.matchMedia('(prefers-color-scheme: dark)').matches;document.documentElement.classList.toggle('dark',d)}catch(e){}",
        },
      ],
    },
  },
})
