import { errorText } from '@/lib/error-text'
import { useInstallation } from '@/features/session'
import * as m from '@/paraglide/messages'
import { PersonPicker } from '@/components/person-picker'
import { useReportDirty } from '@/hooks/use-report-dirty'
import { useAppForm } from '@pleadli/forms-tables/forms'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@pleadli/ui/field'
import { t } from '@pleadli/ui/goey-toaster'
import { Switch } from '@pleadli/ui/switch'
import { useQueryClient } from '@tanstack/react-query'
import { setOfficerInCharge } from './data'
import { useCreateOfficer, useUpdateOfficer } from './queries'
import { officerPostSuggestions, officerRoles, type Officer } from './schema'

export type OfficerFormProps = {
  officer?: Officer
  onSuccess?: (officer: Officer) => void
  onDirtyChange?: (dirty: boolean) => void
}

/** One officer: who they are and what they hold here. A badge number and a
 * password are both optional; an officer with neither is simply on the
 * station's books, which is what a roster and a case record need. */
export function OfficerForm({ officer, onSuccess, onDirtyChange }: OfficerFormProps) {
  const usesPin = useInstallation().data?.authMode === 'pin'
  const createOfficer = useCreateOfficer()
  const updateOfficer = useUpdateOfficer()
  const queryClient = useQueryClient()

  const form = useAppForm({
    defaultValues: {
      name: officer?.name ?? '',
      rank: officer?.rank ?? '',
      post: officer?.post ?? '',
      badgeNumber: officer?.badgeNumber ?? '',
      role: officer?.role ?? 'officer',
      inCharge: officer?.inCharge ?? false,
      active: officer?.active ?? true,
      personId: officer?.personId ?? (null as string | null),
      notes: officer?.notes ?? '',
      password: '',
    },
    onSubmit: async ({ value }) => {
      try {
        const result = officer
          ? await updateOfficer.mutateAsync({
              id: officer.id,
              input: { ...value, password: value.password.trim() ? value.password : null },
            })
          : await createOfficer.mutateAsync({
              name: value.name,
              rank: value.rank,
              post: value.post,
              badgeNumber: value.badgeNumber,
              role: value.role,
              notes: value.notes,
              personId: value.personId,
              password: value.password,
            })
        if (value.inCharge !== (officer?.inCharge ?? false)) await setOfficerInCharge(result.id, value.inCharge)
        if (value.inCharge !== (officer?.inCharge ?? false)) void queryClient.invalidateQueries({ queryKey: ['officers'] })
        t.success(officer ? m["officers.updated"]() : m["officers.added"]())
        onSuccess?.(result)
      } catch (error) {
        t.error(officer ? m["officers.update_failed"]() : m["officers.add_failed"](), {
          description: errorText(error) ?? m["common.try_again"](),
        })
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
        <form.AppField name="name">{(f) => <f.input label={m["common.full_name"]()} />}</form.AppField>

        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="rank">{(f) => <f.input label={m["common.rank"]()} />}</form.AppField>
          <form.AppField name="post">
            {(f) => <f.input label={m["officers.post"]()} placeholder={m["common.eg"]({ examples: officerPostSuggestions.slice(0, 2).join(', ') })} />}
          </form.AppField>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="badgeNumber">{(f) => <f.input label={m["officers.badge_number"]()} placeholder={m["common.optional"]()} />}</form.AppField>
          <form.AppField name="role">{(f) => <f.select label={m["common.role"]()} options={[...officerRoles]} />}</form.AppField>
        </div>

        <form.AppField name="inCharge">
          {(f) => (
            <Field>
              <FieldLabel>{m["officers.in_charge"]()}</FieldLabel>
              <Switch checked={f.state.value} onCheckedChange={f.handleChange} />
              <FieldDescription>{m["officers.in_charge_hint"]()}</FieldDescription>
            </Field>
          )}
        </form.AppField>

        <form.AppField name="personId">
          {(f) => (
            <Field>
              <FieldLabel>{m["officers.linked_person"]()}</FieldLabel>
              <PersonPicker value={f.state.value} onValueChange={f.handleChange} placeholder={m["officers.link_placeholder"]()} />
            </Field>
          )}
        </form.AppField>

        <form.AppField name="notes">{(f) => <f.textarea label={m["common.notes"]()} />}</form.AppField>

        <form.AppField
          name="password"
          validators={{
            // An administrator can change everything, so is never badge-only.
            onSubmit: ({ value, fieldApi }) => {
              const none = !value.trim()
              if (usesPin) {
                // At a PIN desk an officer with no PIN cannot sign in at all.
                if (none) return officer?.hasSignIn ? undefined : m["officers.pin_needed"]()
                return /^\d{6}$/.test(value) ? undefined : m["officers.pin_six"]()
              }
              if (!none && value.length < 8) return m["validation.password_must_be_at_least_8_characters"]()
              return fieldApi.form.getFieldValue('role') === 'admin' && none && !officer?.hasSignIn ? m["officers.admin_needs_password"]() : undefined
            },
          }}
        >
          {(f) => (
            <f.input
              type="password"
              label={usesPin ? (officer?.hasSignIn ? m["officers.new_pin"]() : m["officers.pin"]()) : officer?.hasSignIn ? m["officers.new_password"]() : m["officers.remote_password"]()}
              placeholder={officer?.hasSignIn ? (usesPin ? m["officers.keep_pin"]() : m["officers.keep_password"]()) : usesPin ? m["officers.pin_placeholder"]() : m["common.optional"]()}
              {...(usesPin ? { inputMode: 'numeric' as const, maxLength: 6, autoComplete: 'off' } : {})}
            />
          )}
        </form.AppField>
        <FieldDescription>{usesPin ? m["officers.pin_hint"]() : m["officers.password_hint"]()}</FieldDescription>

        {officer && (
          <form.AppField name="active">
            {(f) => (
              <Field orientation="horizontal">
                <Switch checked={f.state.value} onCheckedChange={f.handleChange} />
                <FieldLabel>{m["officers.active"]()}</FieldLabel>
              </Field>
            )}
          </form.AppField>
        )}
      </FieldGroup>

      <DrawerFooter>
        <form.AppForm>
          <form.submit label={officer ? m["common.save_changes"]() : m["officers.submit"]()} />
        </form.AppForm>
      </DrawerFooter>
    </form>
  )
}
