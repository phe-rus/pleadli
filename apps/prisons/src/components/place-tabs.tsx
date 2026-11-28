import { cn } from '@pleadli/ui/lib/utils'
import { Link } from '@tanstack/react-router'

export type PlaceTab = { id: string; to: string; label: string; count?: number }

/** The tabs of a place that is one thing to the officer but several routes in the application (Welfare: visits and
 * requests; Correspondence: inbox and postbox). Separate routes keep every old link working. */
export function PlaceTabs({ label, tabs, active }: { label: string; tabs: readonly PlaceTab[]; active: string }) {
  return (
    <nav aria-label={label} className="flex gap-1 border-b px-4 pt-2">
      {tabs.map((tab) => (
        <Link
          key={tab.id}
          to={tab.to}
          aria-current={tab.id === active ? 'page' : undefined}
          className={cn(
            '-mb-px border-b-2 px-3 py-2 text-sm transition-colors',
            tab.id === active ? 'border-foreground font-medium text-foreground' : 'border-transparent text-muted-foreground hover:text-foreground',
          )}
        >
          {tab.label}
          {tab.count !== undefined && <span className="tabular-nums text-muted-foreground"> ({tab.count})</span>}
        </Link>
      ))}
    </nav>
  )
}

/** The same strip for tabs that live inside one route and are held in its search string. */
export function InPageTabs<T extends string>({ label, tabs, active, onChange }: { label: string; tabs: readonly { id: T; label: string; count?: number }[]; active: T; onChange: (id: T) => void }) {
  return (
    <div role="tablist" aria-label={label} className="flex gap-1 border-b">
      {tabs.map((tab) => (
        <button
          key={tab.id}
          type="button"
          role="tab"
          aria-selected={tab.id === active}
          onClick={() => onChange(tab.id)}
          className={cn(
            '-mb-px cursor-pointer border-b-2 px-3 py-2 text-sm transition-colors',
            tab.id === active ? 'border-foreground font-medium text-foreground' : 'border-transparent text-muted-foreground hover:text-foreground',
          )}
        >
          {tab.label}
          {tab.count !== undefined && <span className="tabular-nums text-muted-foreground"> ({tab.count})</span>}
        </button>
      ))}
    </div>
  )
}
