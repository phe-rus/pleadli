import { useCreateDraft } from '@/features/documents/queries'
import { useBrand, useJurisdiction } from '@/features/installation'
import { securityStatusOptions } from '@/features/security'
import { ApiError } from '@/lib/api'
import * as m from '@/paraglide/messages'
import { File02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@pleadli/ui/dialog'
import { t } from '@pleadli/ui/goey-toaster'
import { prosecutionNames } from '@pleadli/setup'
import { useQueryClient } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import { useState } from 'react'
import { installationOptions } from '@/features/installation'
import type { MatterDetail } from '@/features/matters/schema'
import { buildOfficeContent, officeLang, officeTemplatesFor, type OfficeContext, type OfficeTemplate } from './office'

/** Starts a paper that belongs to a matter, or to the office itself, and opens it on its page. No criminal file is involved. */
export function NewOfficePaperButton({ matter, label, variant = 'secondary', onMade }: { matter?: MatterDetail | null; label?: string; variant?: 'default' | 'secondary' | 'outline'; onMade?: (id: string) => void }) {
  const [open, setOpen] = useState(false)
  const country = useJurisdiction()
  const { data: brand } = useBrand()
  const queryClient = useQueryClient()
  const create = useCreateDraft()
  const navigate = useNavigate()
  const lang = officeLang(country)
  const templates = officeTemplatesFor(matter ? matter.kind : 'office')

  const make = async (template: OfficeTemplate) => {
    try {
      const [install, status] = await Promise.all([queryClient.fetchQuery(installationOptions()), queryClient.fetchQuery(securityStatusOptions())])
      const ctx: OfficeContext = {
        country,
        names: prosecutionNames(country),
        office: { name: install?.officeName ?? brand?.officeName ?? '', region: install?.region ?? null },
        signer: { name: status?.actor?.name ?? '', rank: status?.actor?.rank ?? null },
        today: Date.now(),
        matter: matter
          ? {
              reference: matter.reference,
              kind: matter.kind,
              subject: matter.subject,
              fromName: matter.identityWithheld ? null : matter.fromName,
              fromRole: matter.fromRole,
              policeStation: matter.policeStation,
              policeReference: matter.policeReference,
              accusedName: matter.accusedName,
              receivedAt: matter.receivedAt,
              outcomeNote: matter.outcomeNote,
              referredTo: matter.referredTo,
            }
          : null,
      }
      const content = buildOfficeContent(template, ctx)
      const doc = await create.mutateAsync({ prosecutionFileId: null, matterId: matter?.id ?? null, decisionId: null, kind: template.id, title: template.title[lang], content })
      setOpen(false)
      if (onMade) onMade(doc.id)
      else void navigate({ to: '/documents/$documentId', params: { documentId: doc.id } })
    } catch (e) {
      t.error(m["doc.prepare_failed"](), { description: e instanceof ApiError || e instanceof Error ? e.message : m["common.try_again"]() })
    }
  }

  return (
    <>
      <Button size="sm" variant={variant} onClick={() => setOpen(true)}>
        {label ?? m["doc.office.new"]()}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-xl">
          <DialogHeader>
            <DialogTitle>{m["doc.office.pick"]()}</DialogTitle>
            <DialogDescription>{matter ? m["doc.office.pick_for_matter"]({ reference: matter.reference }) : m["doc.office.pick_for_office"]()}</DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-2">
            {templates.map((tpl) => (
              <li key={tpl.id}>
                <button type="button" disabled={create.isPending} onClick={() => void make(tpl)} className="flex w-full cursor-pointer items-start gap-3 rounded-xl p-3 text-left ring-1 ring-border/60 transition-colors hover:bg-secondary/50">
                  <HugeiconsIcon icon={File02Icon} className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                  <span className="flex flex-col">
                    <strong lang={lang}>{tpl.title[lang]}</strong>
                    <span className="text-sm text-muted-foreground" lang={lang}>{tpl.about[lang]}</span>
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </DialogContent>
      </Dialog>
    </>
  )
}
