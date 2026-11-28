import * as m from '@/paraglide/messages'
import { useMe } from '@/features/session'
import { useOfficers } from '@/features/officers/queries'
import { format } from '@/lib/date'
import { Button } from '@pleadli/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@pleadli/ui/dropdown-menu'
import { t } from '@pleadli/ui/goey-toaster'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { getCaseHandler, setCaseHandler } from './data'

/** Who is handling this case. Not a rank or a permission: an officer can take a case nobody has, the
 * officer handling it can hand it on, and an administrator can move it. Earlier handlers stay in the audit trail. */
export function CaseHandlerLine({ caseId }: { caseId: string }) {
  const queryClient = useQueryClient()
  const { data: me } = useMe()
  const { data: officers } = useOfficers()
  const { data: handler, isLoading } = useQuery({ queryKey: ['cases', 'handler', caseId], queryFn: () => getCaseHandler(caseId) })
  const assign = useMutation({
    mutationFn: (officerId: string) => setCaseHandler(caseId, officerId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ['cases'] })
      void queryClient.invalidateQueries({ queryKey: ['attention'] })
    },
    onError: (e: Error) => t.error(e.message),
  })
  if (isLoading || !me) return null
  const mayChange = !handler || handler.officerId === me.officerId || me.role === 'admin'
  const others = officers.filter((o) => o.active && o.id !== handler?.officerId)
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-muted-foreground">
      {handler ? (
        <span>
          {m["investigation.handled_by"]()} <span className="font-medium text-foreground">{[handler.officerRank, handler.officerName].filter(Boolean).join(' ')}</span>
          {' · '}
          {m["investigation.handled_since"]({ date: format(handler.assignedAt, 'd MMM yyyy') })}
        </span>
      ) : (
        <span>{m["investigation.nobody_handling"]()}</span>
      )}
      {!handler && me && (
        <Button size="xs" variant="secondary" disabled={assign.isPending} onClick={() => assign.mutate(me.officerId)}>
          {m["investigation.take_case"]()}
        </Button>
      )}
      {handler && mayChange && others.length > 0 && (
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button size="xs" variant="secondary" disabled={assign.isPending}>{m["investigation.hand_over"]()}</Button>} />
          <DropdownMenuContent align="start" className="w-60">
            {others.map((o) => (
              <DropdownMenuItem key={o.id} onClick={() => assign.mutate(o.id)}>
                {[o.rank, o.name].filter(Boolean).join(' ')}
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </div>
  )
}
