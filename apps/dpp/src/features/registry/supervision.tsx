import { api } from '@/lib/api'
import * as m from '@/paraglide/messages'
import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import * as z from 'zod'

const personSchema = z.object({
  staffId: z.string(), name: z.string(), rank: z.string().nullable(), isHead: z.boolean(),
  files: z.number(), needing: z.number(), overdue: z.number(), inCourt: z.number(), complaints: z.number(), advice: z.number(), hearingsToRecord: z.number(),
})
const overviewSchema = z.object({
  people: z.array(personSchema), unallocatedFiles: z.number(), unassignedComplaints: z.number(), unassignedAdvice: z.number(), hearingsToRecord: z.number(), filesOverdue: z.number(),
})

/** How the work is spread across the office, from the same records as every other count. Only those who give work out (and the
 * head of the service) are given it; for anyone else the request is refused and this draws nothing. It shows load and what is
 * waiting, not the contents of protected records. */
export function Supervision() {
  const { data } = useQuery({ queryKey: ['office', 'supervision'] as const, queryFn: async () => overviewSchema.parse(await api('GET', '/api/office/supervision')), retry: false })
  if (!data) return null
  const waiting: [string, number, string][] = [
    [m["office.unallocated"](), data.unallocatedFiles, '/incoming'],
    [m["office.unassigned_complaints"](), data.unassignedComplaints, '/complaints'],
    [m["office.unassigned_advice"](), data.unassignedAdvice, '/advisory'],
    [m["office.to_record"](), data.hearingsToRecord, '/prosecutions'],
    [m["office.overdue"](), data.filesOverdue, '/files'],
  ]
  const th = 'py-2 pr-3 text-[11px] font-semibold tracking-wide text-muted-foreground uppercase'
  return (
    <section aria-label={m["office.spread_title"]()} className="flex flex-col gap-3 rounded-2xl border border-border p-5 print:hidden">
      <h2 className="text-xs font-semibold tracking-wide text-muted-foreground">{m["office.spread_title"]()}</h2>
      <ul className="flex list-none flex-wrap gap-x-8 gap-y-2 p-0 text-sm">
        {waiting.map(([label, n, to]) => (
          <li key={label}>
            <Link to={to} className="no-underline text-foreground">
              <strong className="me-1.5 text-lg tabular-nums">{n}</strong>
              <span className="text-muted-foreground">{label}</span>
            </Link>
          </li>
        ))}
      </ul>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[40rem] border-collapse text-left text-sm">
          <thead>
            <tr className="border-b border-border">
              <th className={th}>{m["office.person"]()}</th>
              <th className={th}>{m["office.files"]()}</th>
              <th className={th}>{m["office.needing"]()}</th>
              <th className={th}>{m["office.in_court"]()}</th>
              <th className={th}>{m["office.complaints"]()}</th>
              <th className={th}>{m["office.advice"]()}</th>
              <th className={th}>{m["office.to_record"]()}</th>
            </tr>
          </thead>
          <tbody>
            {data.people.map((p) => (
              <tr key={p.staffId} className="border-b border-border/50">
                <td className="min-w-40 py-2 pr-3 whitespace-nowrap">
                  <span className="font-medium">{p.name}</span>
                  {p.rank && <span className="block text-xs text-muted-foreground">{p.rank}</span>}
                </td>
                <td className="py-2 pr-3 tabular-nums">{p.files}</td>
                <td className="py-2 pr-3 tabular-nums">{p.needing}{p.overdue > 0 && <span className="ms-1 text-destructive">({m["office.n_overdue"]({ count: p.overdue })})</span>}</td>
                <td className="py-2 pr-3 tabular-nums">{p.inCourt}</td>
                <td className="py-2 pr-3 tabular-nums">{p.complaints}</td>
                <td className="py-2 pr-3 tabular-nums">{p.advice}</td>
                <td className="py-2 pr-3 tabular-nums">{p.hearingsToRecord}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}
