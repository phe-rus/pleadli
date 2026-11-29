import * as m from '@/paraglide/messages'
import * as z from 'zod'

export const stationAssetCategories = [
  { value: 'armory', get label() { return m["assets.category.armory"]() } },
  { value: 'impounded', get label() { return m["assets.category.impounded"]() } },
  { value: 'detainee_property', get label() { return m["assets.category.detainee_property"]() } },
  { value: 'found', get label() { return m["assets.category.found"]() } },
  { value: 'lost', get label() { return m["assets.category.lost"]() } },
] as const

/** The property store holds everything that is not arms. Each kind has its own handling: impounded property is
 * released or disposed of by order, a detained person's property goes back to them, found property goes back to
 * its owner, and a lost-property report stays open until the item turns up. */
export const propertyCategories = ['impounded', 'detainee_property', 'found', 'lost'] as const
export const propertyCategoryOptions = stationAssetCategories.filter((c) => (propertyCategories as readonly string[]).includes(c.value))
export const isProperty = (category: string) => (propertyCategories as readonly string[]).includes(category)
export const stationAssetCategoryLabel = (category: string) => stationAssetCategories.find((c) => c.value === category)?.label ?? category

/** Whether an item is still being held (or a lost report is still open): the first list a store officer reads. */
export const isStillHeld = (status: string) => status === 'in_store' || status === 'open'
export const stationAssetStatuses = [
  { value: 'in_store', get label() { return m["assets.status.in_store"]() } },
  { value: 'issued', get label() { return m["assets.status.issued"]() } },
  { value: 'released', get label() { return m["assets.status.released"]() } },
  { value: 'disposed', get label() { return m["assets.status.disposed"]() } },
  { value: 'open', get label() { return m["assets.status.open"]() } },
  { value: 'recovered', get label() { return m["assets.status.recovered"]() } },
  { value: 'closed', get label() { return m["assets.status.closed"]() } },
] as const

/** What can happen to an item depends on the store: arms are issued out and come back; impounded property is released to its owner or disposed of by order. */
export function stationAssetStatusesFor(category: string) {
  const allowed =
    category === 'armory' ? ['in_store', 'issued'] : category === 'lost' ? ['open', 'recovered', 'closed'] : category === 'detainee_property' ? ['in_store', 'released'] : ['in_store', 'released', 'disposed']
  return stationAssetStatuses.filter((s) => allowed.includes(s.value))
}

export function stationAssetStatusLabel(status: string) {
  return stationAssetStatuses.find((s) => s.value === status)?.label ?? status
}

export const stationAssetSchema = z.object({
  id: z.string(),
  category: z.string(),
  description: z.string(),
  itemIdentifier: z.string().nullable(),
  status: z.string(),
  holderName: z.string().nullable(),
  personId: z.string().nullable(),
  personFirstName: z.string().nullable(),
  personLastName: z.string().nullable(),
  personOtherNames: z.string().nullable(),
  notes: z.string().nullable(),
  createdAt: z.number(),
})

export type StationAsset = z.infer<typeof stationAssetSchema>

export const createStationAssetSchema = z.object({
  category: z.string().min(1, { error: () => m["validation.category_is_required"]() }),
  description: z.string().min(1, { error: () => m["validation.description_is_required"]() }),
  itemIdentifier: z.string(),
  status: z.string().min(1, { error: () => m["validation.status_is_required"]() }),
  holderName: z.string(),
  personId: z.string().nullable(),
  notes: z.string(),
})

export type CreateStationAssetInput = z.infer<typeof createStationAssetSchema>

export function stationAssetPersonName(asset: StationAsset) {
  if (!asset.personId) return null
  return [asset.personLastName, asset.personFirstName, asset.personOtherNames].filter(Boolean).join(', ')
}
