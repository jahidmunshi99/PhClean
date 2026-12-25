import { go } from '../actions'
import type { PageName } from '../state'

/** Pages that belong together. The arrow keys move between them, Enter opens. */
export const Tabs = ({ name, at, pages }: { name: string; at: PageName; pages: [PageName, string][] }) => (
  <nav className="tabs" data-arrows aria-label={name}>
    {pages.map(([page, text]) => (
      <a key={page} href={`#${page}`} data-key={page} aria-current={page === at ? 'page' : undefined} onClick={(e) => { e.preventDefault(); go({ page }) }}>{text}</a>
    ))}
  </nav>
)
