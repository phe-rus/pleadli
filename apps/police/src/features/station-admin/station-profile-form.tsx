import * as m from '@/paraglide/messages'
import { useReportDirty } from '@/hooks/use-report-dirty'
import { useAppForm } from '@pleadli/forms-tables/forms'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { FieldGroup } from '@pleadli/ui/field'
import { t } from '@pleadli/ui/goey-toaster'
import { useSaveStationProfile, useStationProfile } from './queries'

/** The countries the app ships legal rules for, each named as its people name it. Their rules load from the station's country. */
const countryOptions = [
  { value: 'UG', label: 'Uganda' },
  { value: 'KE', label: 'Kenya' },
  { value: 'CD', label: 'République démocratique du Congo' },
]

export type StationProfileFormProps = {
  onSuccess?: () => void
  onDirtyChange?: (dirty: boolean) => void
}

/** The station's own identity, edited in a drawer like every other record
 * in the app; the route itself shows it read-only. */
export function StationProfileForm({ onSuccess, onDirtyChange }: StationProfileFormProps) {
  const { data: profile } = useStationProfile()
  const saveProfile = useSaveStationProfile()

  const form = useAppForm({
    defaultValues: {
      name: profile?.name ?? '',
      address: profile?.address ?? '',
      jurisdiction: profile?.jurisdiction ?? '',
      contact: profile?.contact ?? '',
      ocStationName: profile?.ocStationName ?? '',
      ocStationRank: profile?.ocStationRank ?? '',
      country: profile?.country ?? 'UG',
    },
    onSubmit: async ({ value }) => {
      try {
        await saveProfile.mutateAsync(value)
        t.success(m["station_profile.saved"]())
        onSuccess?.()
      } catch {
        t.error(m["station_profile.save_failed"](), { description: m["common.try_again"]() })
      }
    },
  })

  useReportDirty(form, onDirtyChange)

  return (
    <form
      className="flex flex-1 flex-col gap-4 overflow-y-auto p-4"
      onSubmit={(event) => {
        event.preventDefault()
        event.stopPropagation()
        form.handleSubmit()
      }}
    >
      <FieldGroup>
        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="name">{(f) => <f.input label={m["command.station_name"]()} />}</form.AppField>
          <form.AppField name="jurisdiction">
            {(f) => <f.input label={m["station_profile.jurisdiction"]()} placeholder={m["station_profile.jurisdiction_placeholder"]()} />}
          </form.AppField>
        </div>

        <form.AppField name="country">{(f) => <f.select label={m["station_profile.country"]()} options={countryOptions} />}</form.AppField>

        <form.AppField name="address">{(f) => <f.input label={m["people.address"]()} />}</form.AppField>

        <form.AppField name="contact">
          {(f) => <f.input label={m["station_profile.contact"]()} />}
        </form.AppField>

        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="ocStationName">{(f) => <f.input label={m["station_profile.oc_name"]()} />}</form.AppField>
          <form.AppField name="ocStationRank">{(f) => <f.input label={m["station_profile.oc_rank"]()} />}</form.AppField>
        </div>
      </FieldGroup>

      <DrawerFooter>
        <form.AppForm>
          <form.submit label={m["station_profile.submit"]()} />
        </form.AppForm>
      </DrawerFooter>
    </form>
  )
}
