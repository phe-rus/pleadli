import { m } from '@/paraglide/messages'
import { checkRelay, reopenReceived } from '@/features/relay/data'
import { RelayPostbox, type RelayLabels } from '@pleadli/shell'
import { createFileRoute } from '@tanstack/react-router'
import { usePostboxReading } from '@/features/postbox/reading'

export const Route = createFileRoute('/_public/postbox/')({
  component: RouteComponent,
})

/** This app's own words for the shared postbox. */
const useLabels = (): RelayLabels => ({
  postbox: {
    title: m.postbox_title(),
    intro: m.postbox_intro(),
    inbox: { label: m.postbox_inbox(), empty: m.postbox_empty_inbox() },
    outbox: { label: m.postbox_outbox(), empty: m.postbox_empty_outbox() },
    sent: { label: m.postbox_sent(), empty: m.postbox_empty_sent() },
    status: m.postbox_status(),
  },
  address: { title: m.postbox_address_title(), hint: m.postbox_address_hint(), copy: m.postbox_address_copy(), copied: m.postbox_address_copied(), unknown: m.postbox_address_unknown() },
  checkNow: m.postbox_check_now(),
  checking: m.postbox_checking(),
  connected: (address) => m.postbox_connected({ address }),
  stage: { queued: m.postbox_stage_queued(), sent: m.postbox_stage_sent(), delivered: m.postbox_stage_delivered(), refused: m.postbox_stage_refused(), attention: m.postbox_stage_attention(), expired: m.postbox_stage_expired() },
  turnedAway: (kind) => m.postbox_turned_away({ kind }),
  taken: m.postbox_taken(),
  tryAgain: m.postbox_try_again(),
  // A facility invites a registry; no one invites a facility, so nothing here waits to be answered.
  invitation: () => '',
  invitationBody: () => '',
  answer: '',
  decline: '',
  lastError: (reason) => reason,
})

const useKinds = (): Record<string, string> => ({
  custody_order: m.postbox_kind_custody_order(),
  custody_receipt: m.postbox_kind_custody_receipt(),
  custody_report: m.postbox_kind_custody_report(),
  pairing_invite: m.postbox_kind_pairing_invite(),
  pairing_response: m.postbox_kind_pairing_response(),
  pairing_confirmation: m.postbox_kind_pairing_confirmation(),
})

function RouteComponent() {
  const reading = usePostboxReading()
  const labels = useLabels()
  const kinds = useKinds()
  return <RelayPostbox labels={{ ...labels, postbox: { ...labels.postbox, status: reading.error ? String(reading.error) : labels.postbox.status } }} relay={reading.relay} readIds={reading.readIds} onRead={reading.markRead} kindLabels={kinds} onCheck={() => checkRelay().then(reading.refresh)} onReopen={(id) => reopenReceived(id).then(reading.refresh)} />
}
