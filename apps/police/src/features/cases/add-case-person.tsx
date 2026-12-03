import * as m from '@/paraglide/messages'
import { PersonPicker } from '@/components/person-picker'
import { AddCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { t } from '@pleadli/ui/goey-toaster'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { useState } from 'react'
import { useCaseAccess, useUpdateCase } from './queries'
import { caseRoles, type Case, type CasePerson } from './schema'

/** Adds one person, with a role, to a case that already exists: a witness who came in later, a
 * suspect named in a statement. Saving a case replaces its people, so the people already on it
 * (and, for a restricted case, who may open it) are carried across. */
export function AddCasePerson({ kase, people }: { kase: Case; people: CasePerson[] }) {
  const [personId, setPersonId] = useState<string | null>(null)
  const [role, setRole] = useState<string>('')
  const updateCase = useUpdateCase()
  const { data: access } = useCaseAccess(kase.id, kase.restricted)
  const already = new Set(people.map((p) => `${p.personId}:${p.role}`))
  const ready = !!personId && !!role && !already.has(`${personId}:${role}`) && (!kase.restricted || access !== undefined)

  async function add() {
    if (!personId || !ready) return
    try {
      await updateCase.mutateAsync({
        id: kase.id,
        input: {
          reference: kase.reference,
          summary: kase.summary,
          status: kase.status,
          incidentId: kase.incidentId,
          restricted: kase.restricted,
          people: [...people.map((p) => ({ personId: p.personId, role: p.role })), { personId, role }],
          ...(kase.restricted && access ? { accessOfficerIds: access } : {}),
        },
      })
      t.success(m['cases.person_added']())
      setPersonId(null)
      setRole('')
    } catch {
      t.error(m['cases.update_failed'](), { description: m['common.try_again']() })
    }
  }

  return (
    <div className="flex flex-wrap items-center gap-2">
      <PersonPicker value={personId} onValueChange={setPersonId} placeholder={m['common.find_person']()} />
      <Select items={[...caseRoles]} value={role} onValueChange={(value) => value && setRole(value)}>
        <SelectTrigger size="sm" className="min-w-28" aria-label={m['common.role']()}>
          <SelectValue placeholder={m['common.role']()} />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            {caseRoles.map((r) => (
              <SelectItem key={r.value} value={r.value}>
                {r.label}
              </SelectItem>
            ))}
          </SelectGroup>
        </SelectContent>
      </Select>
      <Button type="button" size="sm" variant="secondary" disabled={!ready || updateCase.isPending} onClick={add}>
        <HugeiconsIcon icon={AddCircleIcon} />
        {m['cases.add_person']()}
      </Button>
    </div>
  )
}
