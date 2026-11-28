import { grantsOptions, useCapabilities } from '@/features/capabilities'
import { staffOptions } from '@/features/installation/queries'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@pleadli/ui/dropdown-menu'
import { t } from '@pleadli/ui/goey-toaster'
import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useGiveOut } from './queries'

/** Giving a file out (or moving it) from the file itself, for whoever the office lets do it. The same
 * act the registry's movement register records, so the step "Give out the file" can be done where it is shown. */
export function GiveOutButton({ fileId, held }: { fileId: string; held: boolean }) {
  const caps = useCapabilities()
  const qc = useQueryClient()
  const { data: staff = [] } = useQuery(staffOptions())
  const { data: grants = [] } = useQuery(grantsOptions())
  const give = useGiveOut()
  const allowed = held ? caps.reassignFiles : caps.allocateFiles
  if (!allowed) return null
  const holders = staff.filter((s) => s.active && (s.isDpp || grants.some((g) => g.role === s.role && g.capability === 'review_files' && g.granted)))
  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button size="sm" variant="secondary" disabled={give.isPending}>{held ? m["registers.reassign"]() : m["registers.give_out_here"]()}</Button>} />
      <DropdownMenuContent align="end" className="w-60">
        {holders.map((s) => (
          <DropdownMenuItem
            key={s.id}
            onClick={() =>
              give.mutate(
                { prosecutionFileId: fileId, staffId: s.id, givenTo: null, note: '' },
                { onSuccess: () => void qc.invalidateQueries(), onError: (e) => t.error(e.message) },
              )
            }
          >
            {[s.name, s.rank].filter(Boolean).join(' · ')}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
