# TypeFix website

Nuxt 3 + Vue 3 + Tailwind CSS landing page for [TypeFix](https://github.com/mamsm-dev/TypeFix),
published with GitHub Pages at <https://mamsm-dev.github.io/TypeFix/>.

This branch (`website`) only contains the site. The application lives on `main`.

```bash
npm install
npm run dev          # http://localhost:3000
NUXT_APP_BASE_URL=/TypeFix/ npm run generate   # static output in .output/public
```

Texts (English and Persian) are in `utils/messages.ts`. The latest release and its
download links are looked up from the GitHub API in the browser, so the site does
not need a rebuild when a new version is released; update the compatibility table
and feature texts by editing the messages when the project changes.
