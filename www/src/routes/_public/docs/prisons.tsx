import { seo } from '@/lib/seo'
import * as m from '@/paraglide/messages'
import { AppGuide } from '@/components/app-guide'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/docs/prisons')({
  head: () => seo({ title: `${m["docs.guide.prisons.title"]()} · Pleadli`, description: m["docs.guide.prisons.lead"](), path: '/docs/prisons' }),
  component: RouteComponent,
})

function RouteComponent() {
  const sections = [
    { title: m["docs.guide.prisons.s1_title"](), body: m["docs.guide.prisons.s1_body"]() },
    { title: m["docs.guide.prisons.s2_title"](), body: m["docs.guide.prisons.s2_body"]() },
    { title: m["docs.guide.prisons.s3_title"](), body: m["docs.guide.prisons.s3_body"]() },
    { title: m["docs.guide.prisons.s4_title"](), body: m["docs.guide.prisons.s4_body"]() },
    { title: m["docs.guide.prisons.s5_title"](), body: m["docs.guide.prisons.s5_body"]() },
    { title: m["docs.guide.prisons.s6_title"](), body: m["docs.guide.prisons.s6_body"]() },
    { title: m["docs.guide.prisons.s7_title"](), body: m["docs.guide.prisons.s7_body"]() },
    { title: m["docs.guide.prisons.s8_title"](), body: m["docs.guide.prisons.s8_body"]() },
  ]
  return <AppGuide label={m["docs.nav.prisons"]()} title={m["docs.guide.prisons.title"]()} lead={m["docs.guide.prisons.lead"]()} sections={sections} noteTitle={m["docs.guide.note_title"]()} note={m["docs.guide.prisons.note"]()} />
}
