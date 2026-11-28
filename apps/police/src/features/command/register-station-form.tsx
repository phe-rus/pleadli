import * as m from '@/paraglide/messages'
import { useReportDirty } from '@/hooks/use-report-dirty'
import { useAppForm } from '@pleadli/forms-tables/forms'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { FieldDescription, FieldGroup } from '@pleadli/ui/field'
import { t } from '@pleadli/ui/goey-toaster'
import { useRegisterStation } from './queries'

/** Adds a station to this command. It is given a station number; the station
 * connects with that number, and an activation code if one is issued. */
export function RegisterStationForm({ onSuccess, onDirtyChange }: { onSuccess?: () => void; onDirtyChange?: (dirty: boolean) => void }) {
  const register = useRegisterStation()
  const form = useAppForm({
    defaultValues: { name: '', region: '', district: '' },
    onSubmit: async ({ value }) => {
      try {
        const station = await register.mutateAsync(value)
        t.success(m["command.registered_as"]({ name: station.name, number: station.stationNumber }))
        onSuccess?.()
      } catch (error) {
        t.error(m["command.register_failed"](), { description: error instanceof Error ? error.message : m["common.try_again"]() })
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
        <form.AppField name="name">{(f) => <f.input label={m["command.station_name"]()} placeholder={m["command.station_name_placeholder"]()} />}</form.AppField>
        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="region">{(f) => <f.input label={m["common.region"]()} />}</form.AppField>
          <form.AppField name="district">{(f) => <f.input label={m["common.district"]()} />}</form.AppField>
        </div>
        <FieldDescription>{m["command.register_hint"]()}</FieldDescription>
      </FieldGroup>
      <DrawerFooter>
        <form.AppForm>
          <form.submit label={m["command.register_submit"]()} />
        </form.AppForm>
      </DrawerFooter>
    </form>
  )
}
