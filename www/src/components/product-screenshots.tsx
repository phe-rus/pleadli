import { productScreenshots } from '@/data/product-screenshots'
import * as m from '@/paraglide/messages'

export function ProductScreenshots({ slug }: { slug: string }) {
  const images = productScreenshots(slug)
  if (!images.length) return null
  return (
    <section className="flex flex-col gap-6 py-10">
      <h2 className="text-xl!">{m['preview.explore']()}</h2>
      <p className="text-sm text-muted-foreground">{m['preview.desktop_note']()}</p>
      <div className="grid gap-8 md:grid-cols-2">
        {images.map((picture) => (
          <figure key={picture.src} className="flex flex-col gap-3">
            <a href={picture.src} target="_blank" rel="noreferrer" aria-label={picture.alt} className="rounded-xl focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-primary">
              <img src={picture.src} alt={picture.alt} width={picture.width} height={picture.height} loading="lazy" decoding="async" className="h-auto w-full rounded-xl" />
            </a>
            <figcaption className="text-sm text-muted-foreground">{picture.alt}</figcaption>
          </figure>
        ))}
      </div>
    </section>
  )
}
