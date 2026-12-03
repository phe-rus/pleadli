import { Badge } from '@pleadli/ui/badge'
import { cn } from '@pleadli/ui/lib/utils'

export type GuideSection = { title: string; body: string }

/** One usage guide: a lead, numbered sections in the order the work happens, and a caveat. */
export function AppGuide({ label, title, lead, sections, noteTitle, note }: {
  label: string
  title: string
  lead: string
  sections: GuideSection[]
  noteTitle: string
  note: string
}) {
  return (
    <div className="flex flex-col gap-8">
      <div className="flex flex-col gap-3">
        <Badge variant="outline" className="w-fit">{label}</Badge>
        <h1 className="text-3xl!">{title}</h1>
        <p>{lead}</p>
      </div>
      <ol className="flex flex-col gap-6 pl-0">
        {sections.map((section, i) => (
          <li key={i} className="flex gap-4 pl-0">
            <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-primary/10 text-sm font-semibold text-primary">{i + 1}</span>
            <div className="flex flex-col gap-1">
              <h2 className="text-lg! font-semibold">{section.title}</h2>
              <p>{section.body}</p>
            </div>
          </li>
        ))}
      </ol>
      <div className={cn('flex flex-col gap-1 rounded-lg border border-primary/30 bg-primary/5 p-4')}>
        <h2 className="text-base!">{noteTitle}</h2>
        <p className="text-sm text-muted-foreground">{note}</p>
      </div>
    </div>
  )
}
