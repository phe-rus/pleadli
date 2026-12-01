import { CommandMenu } from '@/components/command-menu'
import { visibleNav } from '@/data/navigationItems'
import { BrandLogo } from '@/features/brand'
import { SidebarLanguageSelect } from '@/features/i18n'
import { useUnreadCount } from '@/features/notifications'
import { OfficerAvatar, officerRoleLabel } from '@/features/officers'
import { prisonerFolder, prisonersOptions } from '@/features/prisoners'
import { facilityProfileOptions } from '@/features/facility'
import { useHqConfig, usePermissions, useSession, useSignOut } from '@/features/session'
import { m } from '@/paraglide/messages'
import { Add01Icon, ArrowDataTransferHorizontalIcon, DashboardBrowsingIcon, DoorOpenIcon, Folder01Icon, HandshakeIcon, Login02Icon, Mail01Icon, Medicine01Icon, MoreHorizontalIcon, Mortarboard01Icon, Notification01Icon, PrisonerIcon, Shield01Icon, UserGroupIcon } from '@hugeicons/core-free-icons'
import type { NavModel, NavRow, QuickAddItem, ShellConfig, ShellLabels } from '@pleadli/shell'
import { useGo, useWorkspace } from '@pleadli/shell'
import { useQuery } from '@tanstack/react-query'
import { useMemo } from 'react'
import { setMoreOpen, TOGGLE_ASSISTANT_EVENT } from './panel-state'
import { useRecordTitle } from './record-title'
import { HeaderEnd, LicenceBar, RightPanelContent, RightPanelHeader, StatusBar } from './slots'
import { identityForPath, resolveIdentity, tabIcon, tabLabel } from './tab-identity'
import { usePostboxReading } from '@/features/postbox/reading'

const useLabels = (): ShellLabels => ({
  sidebar: m.shell_sidebar(),
  places: m.shell_sidebar(),
  search: m.shell_search_short(),
  quickAdd: m.shell_new(),
  find: m.workspace_find(),
  start: m.workspace_start(),
  settings: m.shell_settings(),
  signOut: m.shell_sign_out(),
  loading: m.shell_loading(),
  openTabs: m.workspace_open_tabs(),
  window: m.shell_window(),
  previousTab: m.shell_previous_tab(),
  nextTab: m.shell_next_tab(),
  previousTabWith: () => m.shell_previous_tab(),
  nextTabWith: () => m.shell_next_tab(),
  pin: m.workspace_pin(),
  unpin: m.workspace_unpin(),
  pinTab: (title) => m.workspace_pin_2({ title }),
  unpinTab: (title) => m.workspace_unpin_2({ title }),
  closeTab: (title) => m.workspace_close({ title }),
  closeWith: () => m.workspace_close_ctrl_w(),
  hideSidebar: m.shell_hide_sidebar(),
  showSidebar: m.shell_show_sidebar(),
  controls: { group: 'Window controls', close: m.ui_close(), minimize: m.ui_minimize(), maximize: m.ui_maximize() },
  rightPanel: {
    title: m.shell_right_panel(),
    empty: m.shell_right_panel(),
    open: m.shell_show_panel(),
    close: m.shell_close_panel(),
    lock: m.shell_lock_panel(),
    unlock: m.shell_unlock_panel(),
    resize: m.shell_resize_panel(),
    widen: m.shell_widen_panel(),
    narrow: m.shell_narrow_panel(),
  },
  error: { title: m.shell_error_title(), body: m.shell_error_body(), retry: m.shell_error_retry() },
  recordTabs: {
    overview: { label: m.shell_rt_overview_label(), empty: m.shell_rt_overview_empty(), action: m.shell_rt_overview_action() },
    papers: { label: m.shell_rt_papers_label(), empty: m.shell_rt_papers_empty(), action: m.shell_rt_papers_action() },
    people: { label: m.shell_rt_people_label(), empty: m.shell_rt_people_empty(), action: m.shell_rt_people_action() },
    history: { label: m.shell_rt_history_label(), empty: m.shell_rt_history_empty(), action: m.shell_rt_history_action() },
  },
})

/** The name each place goes by in the sidebar, the words a prison uses. */
function sidebarName(to: string, fallback: string, headOffice: boolean) {
  if (to === '/legal') return m.nav_sentences()
  if (to === '/reports') return headOffice ? m.nav_returns_statistics() : m.nav_registers()
  if (headOffice && to === '/facilities') return m.nav_regions_prisons()
  if (headOffice && to === '/officers') return m.nav_staff()
  if (to === '/officers') return m.nav_personnel()
  return fallback
}

/** Where each area sits. A prison works by its people first, so they lead,
 * sorted into folders; then the day's work; then the prison itself. Head
 * Office has no prisoners of its own and keeps its network and its staff. */
const groups = {
  facility: [] as { id: string; label: () => string; paths: string[] }[],
  hq: [
    { id: 'work', label: () => m.hq_section_service(), paths: ['/facilities'] },
    { id: 'prison', label: () => m.hq_section_headquarters(), paths: ['/reports', '/officers'] },
  ],
}

const isAt = (pathname: string, to: string) => pathname === to || pathname.startsWith(`${to}/`)
const canSeePrisonersNow = (isHeadOffice: boolean, session: unknown, can: (permission: string) => boolean) => !isHeadOffice && (!session || can('prisoner.read'))

function useNav(): NavModel {
  const { data: hqConfig } = useHqConfig()
  const isHeadOffice = hqConfig?.isHeadOffice ?? false
  const { can } = usePermissions()
  const areas = useMemo(() => {
    const flat = visibleNav(isHeadOffice, undefined).flatMap((item) => [item, ...(item.children ?? [])])
    return new Map(flat.filter((item) => item.to).map((item) => [item.to!, item]))
  }, [isHeadOffice])

  const sections: NavModel['sections'] = []
  const open = (...perms: string[]) => perms.length === 0 || perms.some((p) => can(p))
  const row = (to: string, label: string, icon: NavRow['icon'], perms: readonly string[] = [], match?: NavRow['match']): NavRow => ({
    id: to, to, label, icon, disabled: !open(...perms), disabledReason: m.nav_permission_required(),
    match: match ?? (({ pathname }) => isAt(pathname, to)),
  })
  const population = row('/prisoners', m.nav_prisoners(), PrisonerIcon, ['prisoner.read'], ({ pathname }) => isAt(pathname, '/prisoners') || isAt(pathname, '/legal'))
  population.children = ['remand', 'convicted'].map((view) => ({
    ...row('/prisoners', view === 'remand' ? m.folder_remand() : m.folder_convicted(), PrisonerIcon, ['prisoner.read']),
    id: 'population:' + view, to: '/prisoners?view=' + view,
    match: ({ pathname, search }) => isAt(pathname, '/prisoners') && search.view === view,
  }))
  sections.push({ id: 'main', rows: [row('/postbox', m.nav_postbox(), Mail01Icon), row('/inbox', m.nav_inbox(), Notification01Icon)] })
  if (isHeadOffice) {
    for (const group of groups.hq) {
      const rows = group.paths.flatMap((to) => (areas.has(to) ? [areas.get(to)!] : [])).map((item): NavRow => row(item.to!, sidebarName(item.to!, item.label, true), item.icon, item.requires))
      if (rows.length > 0) sections.push({ id: group.id, label: group.label(), rows })
    }
  } else {
    sections.push({ id: 'custodial', label: m.nav_section_custodial(), rows: [
      row('/procedures/reception', m.nav_reception(), Login02Icon, ['custody.admit'], ({ pathname }) => isAt(pathname, '/procedures/reception')),
      population,
      row('/movements', m.nav_movements(), ArrowDataTransferHorizontalIcon, ['prisoner.read'], ({ pathname }) => isAt(pathname, '/movements') || (isAt(pathname, '/procedures') && !isAt(pathname, '/procedures/reception'))),
    ] })
    sections.push({ id: 'services', label: m.nav_section_prison_services(), rows: [
      row('/security', m.nav_security(), Shield01Icon, ['security.manage', 'security.review']),
      row('/health', m.nav_health(), Medicine01Icon, ['health.read']),
      row(can('prisoner.read') ? '/visits' : '/requests', m.nav_welfare(), HandshakeIcon, ['prisoner.read', 'request.read'], ({ pathname }) => isAt(pathname, '/visits') || isAt(pathname, '/requests')),
      row('/rehabilitation', m.nav_rehabilitation(), Mortarboard01Icon, ['prisoner.read']),
    ] })
    sections.push({ id: 'administration', label: m.nav_section_administration(), rows: [
      row('/documents', m.nav_documents(), Folder01Icon, ['document.read', 'prisoner.read'], ({ pathname }) => isAt(pathname, '/documents') || isAt(pathname, '/library')),
      row(can('accounts.manage') ? '/officers' : can('report.read') ? '/reports' : can('report.generate') ? '/reports/new' : '/officers', m.nav_prison(), UserGroupIcon, ['accounts.manage', 'report.read', 'report.generate'], ({ pathname }) => isAt(pathname, '/officers') || isAt(pathname, '/reports')),
    ] })
  }
  return { today: { id: '/', to: '/', label: m.shell_today(), icon: DashboardBrowsingIcon, match: ({ pathname }) => pathname === '/' }, sections }
}

function useCounts() {
  const postbox = usePostboxReading()
  const { data: hqConfig } = useHqConfig()
  const { can, session } = usePermissions()
  const enabled = canSeePrisonersNow(hqConfig?.isHeadOffice ?? false, session, can)
  const { data: unread = 0 } = useUnreadCount()
  const { data: prisoners = [] } = useQuery({ ...prisonersOptions(''), enabled })
  const out: Record<string, { value: number; urgent?: boolean }> = { '/inbox': { value: unread }, '/postbox': { value: postbox.unread } }
  if (enabled) out['/prisoners'] = { value: prisoners.filter((p) => prisonerFolder('held').match(p, new Set())).length }
  return out
}

function useSearch() {
  const { can, session } = usePermissions()
  return { enabled: !session || can('prisoner.read') || can('hq.locate'), menu: CommandMenu }
}

/** What an officer most often needs to do next, filtered by what they may do
 * and by what is open: starting a procedure, and, when a prisoner's file is in
 * view, the procedures that concern that person. */
function useQuickAdd(): QuickAddItem[] {
  const { tabs, activeKey } = useWorkspace()
  const { data: hqConfig } = useHqConfig()
  const { can, session } = usePermissions()
  const go = useGo()
  if (hqConfig?.isHeadOffice || (session && !can('prisoner.read'))) return []
  const active = tabs.find((tab) => tab.key === activeKey)
  const person = active?.kind === 'prisoner' ? identityForPath(active.to) : null
  const items: QuickAddItem[] = [
    { id: 'reception', label: m.workspace_receive_someone(), icon: Login02Icon, run: () => go('/procedures/reception') },
    { id: 'receive', label: m.workspace_receive_a_transfer(), icon: ArrowDataTransferHorizontalIcon, run: () => go('/procedures/receive') },
    { id: 'more', label: m.workspace_visit_court_request_more(), icon: MoreHorizontalIcon, run: () => setMoreOpen(true) },
  ]
  if (person?.kind === 'prisoner') {
    items.push(
      { id: 'discharge', label: `${m.workspace_discharge()}: ${active?.title ?? ''}`, icon: DoorOpenIcon, run: () => go(`/procedures/discharge/${person.recordId}`) },
      { id: 'transfer', label: `${m.workspace_transfer_out()}: ${active?.title ?? ''}`, icon: Add01Icon, run: () => go(`/procedures/transfer/${person.recordId}`) },
    )
  }
  return items
}

function useBrand() {
  const { data: hqConfig } = useHqConfig()
  const { data: profile } = useQuery({ ...facilityProfileOptions(), retry: false })
  return { product: m.app_name(), office: (hqConfig?.isHeadOffice ? m.shell_head_office() : profile?.name?.trim()) ?? '', crest: <BrandLogo className="size-8 shrink-0" /> }
}

function useFooter() {
  const { data: session } = useSession()
  const signOut = useSignOut()
  const officer = session?.officer
  return {
    person: officer && { name: officer.name, sub: m.ui_badge({ badgeNumber: officer.badgeNumber, role: officerRoleLabel(officer.role) }), initials: '', avatar: <OfficerAvatar officer={officer} size={28} /> },
    languageSelect: <SidebarLanguageSelect />,
    settingsTo: '/settings',
    onSignOut: session ? () => signOut.mutate() : undefined,
  }
}

/** Prisons' description of itself to the shell. */
export const shellConfig: ShellConfig = {
  labels: useLabels,
  brand: useBrand,
  nav: useNav,
  counts: useCounts,
  home: { key: 'today', kind: 'today', to: '/', title: () => m.workspace_today() },
  identity: { resolve: resolveIdentity, icon: tabIcon, label: tabLabel, useRecordTitle },
  search: useSearch,
  quickAdd: useQuickAdd,
  footer: useFooter,
  persistedExtras: ['sidebarView', 'rightMode', 'areasTouched'],
  rightPanelTemporary: true,
  rightToggle: 'app',
  onShortcut: (event) => {
    if (event.key.toLowerCase() !== 'j' || !(event.ctrlKey || event.metaKey) || event.altKey) return false
    window.dispatchEvent(new Event(TOGGLE_ASSISTANT_EVENT))
    return true
  },
  slots: { licenceBar: LicenceBar, headerEnd: HeaderEnd, statusBar: StatusBar, rightPanelHeader: RightPanelHeader, rightPanel: RightPanelContent },
}

