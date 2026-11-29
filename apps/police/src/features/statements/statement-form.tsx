import * as m from '@/paraglide/messages'
import { useMe } from '@/features/session'
import { OfficerPicker } from '@/features/officers'
import { PersonPicker } from '@/components/person-picker'
import { AttachmentsField, entityTypes } from '@/features/attachments'
import { casesOptions, type Case } from '@/features/cases'
import { useReportDirty } from '@/hooks/use-report-dirty'
import { RichTextInput } from '@pleadli/rich-text'
import { useAppForm } from '@pleadli/forms-tables/forms'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { Field, FieldGroup, FieldLabel } from '@pleadli/ui/field'
import { Input } from '@pleadli/ui/input'
import { t } from '@pleadli/ui/goey-toaster'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { useSuspenseQuery } from '@tanstack/react-query'
import { createStatementSchema, type Statement } from './schema'
import { useCreateStatement, useUpdateStatement } from './queries'
import { SpokenStatement } from './spoken-statement'
import { blobToBase64 } from './use-speech-recorder'
import { api } from '@/lib/api'
import { useRef, useState } from 'react'

export type StatementFormProps = {
  statement?: Statement
  onSuccess?: (statement: Statement) => void
  onDirtyChange?: (dirty: boolean) => void
  /** Opened from inside a case: the paper starts attached to it. */
  caseId?: string
  /** Opened from the case: the person whose statement is being taken. */
  personId?: string
}

function toDatetimeLocal(ms: number) {
  const d = new Date(ms)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`
}

export function StatementForm({ statement, caseId, personId, onSuccess, onDirtyChange }: StatementFormProps) {
  const createStatement = useCreateStatement()
  const updateStatement = useUpdateStatement()
  const { data: cases } = useSuspenseQuery(casesOptions(''))

  const { data: me } = useMe()
  // The recording of a spoken statement, sealed with the statement once it exists.
  const recording = useRef<Blob | null>(null)
  const [transcriptRevision, setTranscriptRevision] = useState(0)
  const form = useAppForm({
    defaultValues: {
      content: statement?.content ?? '',
      personId: statement?.personId ?? personId ?? '',
      caseId: statement?.caseId ?? caseId ?? (null as string | null),
      // A new record is taken, drawn up or granted by whoever is signed in; an edit keeps who was recorded.
      officerId: statement ? statement.officerId : (me?.officerId ?? (null as string | null)),
      officerName: statement?.officerName ?? '',
      givenAt: statement ? toDatetimeLocal(statement.givenAt) : toDatetimeLocal(Date.now()),
    },
    validators: {
      onSubmit: ({ value }) => {
        const parsed = createStatementSchema.safeParse({
          ...value,
          givenAt: new Date(value.givenAt).getTime(),
        })
        return parsed.success ? undefined : parsed.error.issues[0]?.message
      },
    },
    onSubmit: async ({ value, formApi }) => {
      try {
        const input = { ...value, givenAt: new Date(value.givenAt).getTime() }
        const result = statement
          ? await updateStatement.mutateAsync({ id: statement.id, input })
          : await createStatement.mutateAsync(input)
        if (recording.current) {
          try {
            const mime = recording.current.type.toLowerCase()
            const extension = mime.includes('mp4') ? 'm4a' : mime.includes('ogg') ? 'ogg' : 'webm'
            await api('/attachments/bytes', {
              method: 'POST',
              body: JSON.stringify({ entityType: entityTypes.statement, entityId: result.id, fileName: `${m["statements.spoken_audio_name"]()}.${extension}`, dataBase64: await blobToBase64(recording.current) }),
            })
          } catch {
            t.error(m["statements.spoken_audio_failed"]())
          }
          recording.current = null
        }
        t.success(statement ? m["statements.updated"]() : m["statements.recorded"]())
        if (!statement) formApi.reset()
        onSuccess?.(result)
      } catch {
        t.error(statement ? m["statements.update_failed"]() : m["statements.record_failed"](), {
          description: m["common.try_again"](),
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
        <form.AppField name="personId">
          {(f) => (
            <Field>
              <FieldLabel>{m["statements.given_by"]()}</FieldLabel>
              <PersonPicker value={f.state.value || null} onValueChange={(id) => f.handleChange(id ?? '')} />
            </Field>
          )}
        </form.AppField>

        <form.Subscribe selector={(state) => state.values.content}>
          {(content) => (
            <SpokenStatement
              hasText={content.trim() !== ''}
              onWords={(text) => {
                form.setFieldValue('content', text)
                setTranscriptRevision((revision) => revision + 1)
              }}
              onAudio={(audio) => (recording.current = audio)}
            />
          )}
        </form.Subscribe>

        <form.AppField name="content">
          {(f) => (
            <Field data-invalid={f.state.meta.isTouched && !f.state.meta.isValid}>
              <FieldLabel>{m["statements.statement"]()}</FieldLabel>
              <RichTextInput key={transcriptRevision} value={f.state.value} onChange={f.handleChange} placeholder={m["statements.placeholder"]()} />
            </Field>
          )}
        </form.AppField>

        <div className="grid grid-cols-2 gap-3">
          <form.AppField name="officerId">
            {(f) => <OfficerPicker label={m["statements.taken_by"]()} value={f.state.value} onValueChange={f.handleChange} />}
          </form.AppField>
          <form.Subscribe selector={(state) => state.values.officerId}>
            {(officerId) =>
              officerId ? null : (
                <>
                <form.AppField name="officerName">{(f) => <f.input label={m["common.name"]()} />}</form.AppField>
                </>
              )
            }
          </form.Subscribe>
          <form.AppField name="givenAt">
            {(f) => (
              <Field>
                <FieldLabel>{m["statements.given_at"]()}</FieldLabel>
                <Input
                  type="datetime-local"
                  value={f.state.value}
                  onChange={(e) => f.handleChange(e.target.value)}
                />
              </Field>
            )}
          </form.AppField>
        </div>

        <form.AppField name="caseId">
          {(f) => (
            <Field>
              <FieldLabel>{m["common.related_case"]()}</FieldLabel>
              <Select
                items={[{ value: '', label: m["common.none"]() }, ...cases.map((c: Case) => ({ value: c.id, label: c.reference }))]}
                value={f.state.value ?? ''}
                onValueChange={(value) => f.handleChange(value || null)}
              >
                <SelectTrigger className="w-full">
                  <SelectValue placeholder={m["common.none"]()} />
                </SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    <SelectItem value="">{m["common.none"]()}</SelectItem>
                    {cases.map((c: Case) => (
                      <SelectItem key={c.id} value={c.id}>
                        {c.reference}
                      </SelectItem>
                    ))}
                  </SelectGroup>
                </SelectContent>
              </Select>
            </Field>
          )}
        </form.AppField>

        <AttachmentsField entityType={entityTypes.statement} entityId={statement?.id} />
      </FieldGroup>

      <DrawerFooter>
        <form.AppForm>
          <form.submit label={statement ? m["common.save_changes"]() : m["statements.submit"]()} />
        </form.AppForm>
      </DrawerFooter>
    </form>
  )
}
