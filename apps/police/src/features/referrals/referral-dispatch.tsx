import * as m from '@/paraglide/messages'
import { listConnections, exportReferral, savePackage } from '@/features/exchange/data'
import { getRelay, sendByPostbox } from '@/features/relay/data'
import { Button } from '@pleadli/ui/button'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import type { Referral } from './schema'

/** Dispatch is outside the printable paper. Preparing or printing it does not send it. */
export function ReferralDispatch({ referral }: { referral: Referral }) {
  const qc = useQueryClient()
  const connections = useQuery({ queryKey: ['exchange', 'connections'], queryFn: listConnections })
  const relay = useQuery({ queryKey: ['exchange', 'relay'], queryFn: getRelay })
  const [selected, setSelected] = useState<string | null>(null)
  const trusted = (connections.data ?? []).filter((c) => c.status === 'trusted')
  const office = trusted.find((c) => c.id === selected)
  const dispatch = useMutation({
    mutationFn: async (route: 'file' | 'postbox') => {
      if (!office) throw new Error(m['exchange.choose_office']())
      if (route === 'postbox') await sendByPostbox(referral.id, office.id)
      else {
        const sealed = await exportReferral(referral.id, 'file', office.id)
        if (!await savePackage(sealed)) throw new Error(m['common.save_failed']())
      }
      return route
    },
    onSuccess: async () => {
      await Promise.all([qc.invalidateQueries({ queryKey: ['exchange'] }), qc.invalidateQueries({ queryKey: ['postbox'] }), qc.invalidateQueries({ queryKey: ['referrals'] })])
    },
  })
  const items = trusted.map((c) => ({ value: c.id, label: c.officeJurisdiction ? `${c.officeName} · ${c.officeJurisdiction}` : c.officeName }))
  const error = dispatch.error ?? connections.error ?? relay.error
  return (
    <section className="flex flex-col gap-3 border-b border-border/60 p-3 print:hidden">
      <p className="font-medium">{m['exchange.send_title']()}</p>
      <p className="text-sm text-muted-foreground">{m['exchange.send_hint']()}</p>
      {connections.isSuccess && !trusted.length ? <p className="text-sm">{m['exchange.send_blocked']()}</p> : (
        <div className="flex flex-wrap items-center gap-2">
          <Select items={items} value={office?.id ?? null} onValueChange={(value) => { setSelected(value); dispatch.reset() }} disabled={dispatch.isPending}>
            <SelectTrigger aria-label={m['exchange.choose_office']()} className="min-w-0 flex-1"><SelectValue placeholder={m['exchange.choose_office']()} /></SelectTrigger>
            <SelectContent><SelectGroup>{items.map((item) => <SelectItem key={item.value} value={item.value}>{item.label}</SelectItem>)}</SelectGroup></SelectContent>
          </Select>
          <Button size="sm" variant="secondary" disabled={!office || dispatch.isPending} onClick={() => dispatch.mutate('file')}>{m['exchange.save_file']()}</Button>
          <Button size="sm" disabled={!office || !relay.data?.ready || dispatch.isPending} onClick={() => dispatch.mutate('postbox')}>{m['relay.send_postbox']()}</Button>
        </div>
      )}
      {error && <p role="alert" className="text-sm text-destructive">{error instanceof Error ? error.message : String(error)}</p>}
      {dispatch.isSuccess && <p role="status" className="text-sm">{dispatch.data === 'postbox' ? m['relay.queued']() : m['exchange.package_saved']()}</p>}
    </section>
  )
}
