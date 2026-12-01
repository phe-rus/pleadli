import { Createpanel } from '@/components/create-panel'
import { TransferBoard } from '@/features/transfers'
import { usePermissions } from '@/features/session'
import { ApiError } from '@/lib/api'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Button, buttonVariants } from '@pleadli/ui/button'
import { Field, FieldLabel } from '@pleadli/ui/field'
import { t } from '@pleadli/ui/goey-toaster'
import { Input } from '@pleadli/ui/input'
import { Textarea } from '@pleadli/ui/textarea'
import { Link } from '@tanstack/react-router'
import { useState, type ReactNode } from 'react'
import { useGateAction, useGateCourt, useGateDischarges, type DischargeRow, type GateCourt } from './queries'

const fail = (error: unknown) => t.error(m.gate_could_not(), { description: error instanceof ApiError ? error.message : m.security_try_again() })


function Line({ children }: { children: ReactNode }) {
  return <li className="flex flex-wrap items-center justify-between gap-3 border-b py-3 text-sm">{children}</li>
}

/**
 * The Gate: every crossing of the boundary. A court production order or an authorised discharge is the authority;
 * this page records the person actually leaving and coming back. Leaving for court never changes custody, so a person
 * out at court is still counted as in custody and shown as away.
 */
export function GatePage() {
  const { can } = usePermissions()
  const court = useGateCourt()
  const discharges = useGateDischarges()
  const canGate = can('gate.manage')
  const waiting = (court.data ?? []).filter((c) => !c.departedAt)
  const out = (court.data ?? []).filter((c) => c.departedAt)
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m.gate_title()}</h1>
          <p className="md:max-w-xl">{m.gate_intro()}</p>
        </div>
        <div className="page-actions">
          {can('court.manage') && <Link to="/court-orders" className={buttonVariants({ size: 'sm', variant: 'secondary' })}>{m.nav_court_orders()}</Link>}
          <Link to="/procedures/receive" className={buttonVariants({ size: 'sm' })}>
            {m.route_movements_receive_a_transfer()}
          </Link>
        </div>
      </header>

      <section className="flex flex-col gap-1">
        <h3>{m.gate_discharges_heading()}</h3>
        {(discharges.data ?? []).length === 0 ? <p className="py-3 text-sm text-muted-foreground">{m.gate_discharges_empty()}</p> : <ul>{(discharges.data ?? []).map((d) => <DischargeLine key={d.id} d={d} />)}</ul>}
      </section>

      <section className="flex flex-col gap-1">
        <h3>{m.gate_court_heading()}</h3>
        <h4 className="pt-2 text-sm text-muted-foreground">{m.gate_court_leaving()}</h4>
        {waiting.length === 0 ? <p className="py-2 text-sm text-muted-foreground">{m.gate_court_leaving_empty()}</p> : <ul>{waiting.map((c) => <CourtLine key={c.id} c={c} canGate={canGate} />)}</ul>}
        <h4 className="pt-4 text-sm text-muted-foreground">{m.gate_court_out()}</h4>
        {out.length === 0 ? <p className="py-2 text-sm text-muted-foreground">{m.gate_court_out_empty()}</p> : <ul>{out.map((c) => <CourtLine key={c.id} c={c} canGate={canGate} />)}</ul>}
      </section>

      <section className="flex flex-col gap-1">
        <h3>{m.gate_transfers_heading()}</h3>
        <TransferBoard />
      </section>
    </article>
  )
}

function CourtLine({ c, canGate }: { c: GateCourt; canGate: boolean }) {
  const depart = useGateAction<{ id: string }>((v) => `/api/prisons/court-productions/${v.id}/depart`)
  const back = useGateAction<{ id: string; note: string | null }>((v) => `/api/prisons/court-productions/${v.id}/return`, (v) => ({ note: v.note }))
  const [open, setOpen] = useState(false)
  const [note, setNote] = useState('')
  const particulars = useGateAction<{ id: string; courtReference: string }>((v) => `/api/prisons/court-productions/${v.id}/particulars`, (v) => ({ courtReference: v.courtReference, purpose: c.purpose }))
  const [refOpen, setRefOpen] = useState(false)
  const [ref, setRef] = useState(c.courtReference ?? '')
  const missing = !c.courtReference?.trim()
  return (
    <Line>
      <div className="flex flex-col">
        <Link to="/prisoners/$prisonerId" params={{ prisonerId: c.prisonerId }} className="font-medium hover:underline">
          {c.firstName} {c.lastName}
        </Link>
        <span className="text-muted-foreground">{c.courtReference?.trim() ? m.gate_court_scheduled_for({ reference: c.courtReference, date: format(c.productionDate, 'PP') }) : m.gate_court_scheduled_no_ref({ date: format(c.productionDate, 'PP') })}</span>
        {c.departedAt && <span className="text-muted-foreground">{m.gate_out_since({ when: format(c.departedAt, 'PPp'), name: c.departedBy ?? '' })}</span>}
        {missing && <span className="text-muted-foreground">{m.gate_court_needs_authority()}</span>}
      </div>
      <div className="flex items-center gap-2">
        <Badge variant="outline">{m.gate_still_in_custody()}</Badge>
        {canGate && (
          <Createpanel open={refOpen} onOpenChange={setRefOpen} isDirty={false} trigger={<Button size="sm" variant="outline">{missing ? m.gate_court_add_particulars() : m.gate_court_edit_particulars()}</Button>} headings={{ title: m.gate_court_particulars_title(), description: `${c.firstName} ${c.lastName}` }}>
            <div className="panel-body">
              <Field>
                <FieldLabel>{m.gate_court_reference_label()}</FieldLabel>
                <Input value={ref} onChange={(e) => setRef(e.target.value)} />
              </Field>
              <Button disabled={particulars.isPending} onClick={() => particulars.mutate({ id: c.id, courtReference: ref }, { onSuccess: () => { t.success(m.gate_court_particulars_saved()); setRefOpen(false) }, onError: fail })}>{m.gate_court_save_particulars()}</Button>
            </div>
          </Createpanel>
        )}
        {canGate && !c.departedAt && (
          <Button size="sm" disabled={depart.isPending} onClick={() => depart.mutate({ id: c.id }, { onSuccess: () => t.success(m.gate_departed()), onError: fail })}>
            {m.gate_depart()}
          </Button>
        )}
        {canGate && c.departedAt && (
          <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm">{m.gate_return()}</Button>} headings={{ title: m.gate_return(), description: `${c.firstName} ${c.lastName}` }}>
            <div className="panel-body">
              <Field>
                <FieldLabel>{m.gate_return_note()}</FieldLabel>
                <Textarea value={note} onChange={(e) => setNote(e.target.value)} />
              </Field>
              <Button disabled={back.isPending} onClick={() => back.mutate({ id: c.id, note: note || null }, { onSuccess: () => { t.success(m.gate_returned()); setOpen(false) }, onError: fail })}>
                {m.gate_return()}
              </Button>
            </div>
          </Createpanel>
        )}
      </div>
    </Line>
  )
}

function DischargeLine({ d }: { d: DischargeRow }) {
  const { can } = usePermissions()
  const execute = useGateAction<{ id: string }>((v) => `/api/prisons/discharge-orders/${v.id}/execute`, () => ({ releasedAt: Date.now() }))
  const withdraw = useGateAction<{ id: string; reason: string }>((v) => `/api/prisons/discharge-orders/${v.id}/withdraw`, (v) => ({ reason: v.reason }))
  const [open, setOpen] = useState(false)
  const [reason, setReason] = useState('')
  return (
    <Line>
      <div className="flex flex-col">
        <Link to="/prisoners/$prisonerId" params={{ prisonerId: d.prisonerId }} className="font-medium hover:underline">
          {d.firstName} {d.lastName}
        </Link>
        <span className="text-muted-foreground">{m.gate_authority({ authority: d.basis || d.orderedBy || d.releaseType })}</span>
        <span className="text-muted-foreground">{m.gate_authorised_by({ name: d.authorisedBy, when: format(d.authorisedAt, 'PPp') })}</span>
      </div>
      <div className="flex items-center gap-2">
        {d.exceptionReason && <Badge variant="outline">{m.gate_exception_noted()}</Badge>}
        {can('discharge.execute') && (
          <Button size="sm" disabled={execute.isPending} onClick={() => execute.mutate({ id: d.id }, { onSuccess: () => t.success(m.gate_left()), onError: fail })}>
            {m.gate_let_go()}
          </Button>
        )}
        {can('discharge.authorise') && (
          <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm" variant="outline">{m.gate_withdraw()}</Button>} headings={{ title: m.gate_withdraw(), description: `${d.firstName} ${d.lastName}` }}>
            <div className="panel-body">
              <Field>
                <FieldLabel>{m.gate_withdraw_why()}</FieldLabel>
                <Textarea value={reason} onChange={(e) => setReason(e.target.value)} />
              </Field>
              <Button disabled={withdraw.isPending || !reason.trim()} onClick={() => withdraw.mutate({ id: d.id, reason }, { onSuccess: () => setOpen(false), onError: fail })}>
                {m.gate_withdraw_confirm()}
              </Button>
            </div>
          </Createpanel>
        )}
      </div>
    </Line>
  )
}
