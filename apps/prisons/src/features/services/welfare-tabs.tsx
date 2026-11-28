import { PlaceTabs } from '@/components/place-tabs'
import { usePermissions } from '@/features/session'
import { m } from '@/paraglide/messages'

/** Welfare is one place to the officer: family contact (visits) and what prisoners ask for or complain about. */
export function WelfareTabs({ active }: { active: 'visits' | 'requests' }) {
  const { can } = usePermissions()
  const tabs = [{ id: 'visits', to: '/visits', label: m.welfare_visits() }, ...(can('request.read') ? [{ id: 'requests', to: '/requests', label: m.welfare_requests() }] : [])]
  return <PlaceTabs label={m.welfare_title()} tabs={tabs} active={active} />
}

/** Correspondence is the inbox of notices and the postbox to other institutions, read as one place. */
export function CorrespondenceTabs({ active }: { active: 'inbox' | 'postbox' }) {
  return (
    <PlaceTabs
      label={m.nav_correspondence()}
      tabs={[
        { id: 'inbox', to: '/inbox', label: m.nav_inbox() },
        { id: 'postbox', to: '/postbox', label: m.nav_postbox() },
      ]}
      active={active}
    />
  )
}
