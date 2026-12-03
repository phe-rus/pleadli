import { seo } from '@/lib/seo'
import * as m from '@/paraglide/messages'
import { AppGuide } from '@/components/app-guide'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/docs/dpp')({
  head: () => seo({ title: `${m["docs.guide.dpp.title"]()} · Pleadli`, description: m["docs.guide.dpp.lead"](), path: '/docs/dpp' }),
  component: RouteComponent,
})

function RouteComponent() {
  const sections = [
    { title: m["docs.guide.dpp.s1_title"](), body: m["docs.guide.dpp.s1_body"]() },
    { title: m["docs.guide.dpp.s2_title"](), body: m["docs.guide.dpp.s2_body"]() },
    { title: m["docs.guide.dpp.s3_title"](), body: m["docs.guide.dpp.s3_body"]() },
    { title: m["docs.guide.dpp.s4_title"](), body: m["docs.guide.dpp.s4_body"]() },
    { title: m["docs.guide.dpp.s5_title"](), body: m["docs.guide.dpp.s5_body"]() },
    { title: m["docs.guide.dpp.s6_title"](), body: m["docs.guide.dpp.s6_body"]() },
    { title: m["docs.guide.dpp.s7_title"](), body: m["docs.guide.dpp.s7_body"]() },
    { title: m["docs.guide.dpp.s8_title"](), body: m["docs.guide.dpp.s8_body"]() },
  ]
  return <AppGuide label={m["docs.nav.dpp"]()} title={m["docs.guide.dpp.title"]()} lead={m["docs.guide.dpp.lead"]()} sections={sections} noteTitle={m["docs.guide.note_title"]()} note={m["docs.guide.dpp.note"]()} />
}
