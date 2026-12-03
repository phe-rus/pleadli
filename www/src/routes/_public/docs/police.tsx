import { seo } from '@/lib/seo'
import * as m from '@/paraglide/messages'
import { AppGuide } from '@/components/app-guide'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/docs/police')({
  head: () => seo({ title: `${m["docs.guide.police.title"]()} · Pleadli`, description: m["docs.guide.police.lead"](), path: '/docs/police' }),
  component: RouteComponent,
})

function RouteComponent() {
  const sections = [
    { title: m["docs.guide.police.s1_title"](), body: m["docs.guide.police.s1_body"]() },
    { title: m["docs.guide.police.s2_title"](), body: m["docs.guide.police.s2_body"]() },
    { title: m["docs.guide.police.s3_title"](), body: m["docs.guide.police.s3_body"]() },
    { title: m["docs.guide.police.s4_title"](), body: m["docs.guide.police.s4_body"]() },
    { title: m["docs.guide.police.s5_title"](), body: m["docs.guide.police.s5_body"]() },
    { title: m["docs.guide.police.s6_title"](), body: m["docs.guide.police.s6_body"]() },
    { title: m["docs.guide.police.s7_title"](), body: m["docs.guide.police.s7_body"]() },
  ]
  return <AppGuide label={m["docs.nav.police"]()} title={m["docs.guide.police.title"]()} lead={m["docs.guide.police.lead"]()} sections={sections} noteTitle={m["docs.guide.note_title"]()} note={m["docs.guide.police.note"]()} />
}
