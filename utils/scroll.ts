/**
 * In-page navigation without touching the router or the page path.
 * Plain hash links get resolved against the Nuxt router's base path and end up
 * as /TypeFix/TypeFix/#section; this keeps the browser on the current URL.
 */
export function scrollToSection(event: MouseEvent, id: string) {
  const target = id === 'top' ? null : document.getElementById(id)
  if (id !== 'top' && !target) return
  event.preventDefault()
  if (target) {
    target.scrollIntoView({ behavior: 'smooth', block: 'start' })
  } else {
    window.scrollTo({ top: 0, behavior: 'smooth' })
  }
  history.replaceState(history.state, '', id === 'top' ? window.location.pathname : `#${id}`)
}
