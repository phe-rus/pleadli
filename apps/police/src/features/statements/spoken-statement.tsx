import * as m from '@/paraglide/messages'
import { api } from '@/lib/api'
import { AlertCircleIcon, CheckmarkCircle02Icon, Download04Icon, Mic01Icon, StopIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { Field } from '@pleadli/ui/field'
import { cn } from '@pleadli/ui/lib/utils'
import { Progress } from '@pleadli/ui/progress'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { useSpeechRecorder } from './use-speech-recorder'

type Status = { available: boolean; reason: string; installing: boolean; downloadedBytes: number; totalBytes: number; installError: string | null }

const languages = () => [
  { value: 'en', label: m['statements.spoken_en']() },
  { value: 'sw', label: m['statements.spoken_sw']() },
  { value: 'fr', label: m['statements.spoken_fr']() },
  { value: 'auto', label: m['statements.spoken_auto']() },
]

/** One small coloured state, so the officer can tell at a glance whether this can write words yet,
 * is listening, or is finishing. Colour is never the only signal: each carries words and a mark. */
function StateChip({ tone, children }: { tone: 'ready' | 'needs' | 'recording' | 'working'; children: string }) {
  const tones = {
    ready: 'bg-success/10 text-success ring-success/25',
    needs: 'bg-warning/15 text-warning-foreground ring-warning/30',
    recording: 'bg-destructive/10 text-destructive ring-destructive/25',
    working: 'bg-info/10 text-info ring-info/25',
  }
  return (
    <span className={cn('inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-medium ring-1', tones[tone])}>
      <span className="size-1.5 rounded-full bg-current" aria-hidden />
      {children}
    </span>
  )
}

/**
 * Takes a statement by voice: records, writes the words as they are said (on this computer), and
 * hands both up. The words are a draft for the officer to read against the recording and correct.
 */
export function SpokenStatement({ hasText, onWords, onAudio, onBusyChange }: { hasText: boolean; onWords: (text: string) => void; onAudio: (audio: Blob | null) => void; onBusyChange: (busy: boolean) => void }) {
  const [language, setLanguage] = useState('en')
  const { data: status } = useQuery<Status>({ queryKey: ['transcription-status'], queryFn: () => api('/transcription/status'), staleTime: 60_000, refetchInterval: (q) => (q.state.data?.installing ? 1000 : false) })
  const queryClient = useQueryClient()
  const rec = useSpeechRecorder(language, status?.available === true)
  const [audioUrl, setAudioUrl] = useState<string | null>(null)
  useEffect(() => {
    if (!rec.audio) { setAudioUrl(null); return }
    const url = URL.createObjectURL(rec.audio)
    setAudioUrl(url)
    return () => URL.revokeObjectURL(url)
  }, [rec.audio])
  const words = rec.lines.map((l) => l.text).join(' ')
  const starting = rec.state === 'starting'
  const recording = rec.state === 'recording'
  const finishing = rec.state === 'finishing'
  const percent = status?.installing && status.totalBytes > 0 ? Math.round((status.downloadedBytes / status.totalBytes) * 100) : 0

  useEffect(() => onBusyChange(rec.state !== 'idle'), [rec.state, onBusyChange])

  async function toggle() {
    if (recording) {
      await rec.stop()
    } else {
      // Do not replace an unfiled recording with a new one.
      if (rec.audio) return
      onBusyChange(true)
      await rec.start()
    }
  }

  // Once recording has finished, give the recording up to the form and fill an empty statement.
  const handed = useRef<Blob | null>(null)
  useEffect(() => {
    if (rec.audio && rec.audio !== handed.current) {
      handed.current = rec.audio
      onAudio(rec.audio)
      if (!hasText && words && !rec.error) onWords(words)
    }
  }, [rec.audio, rec.error, hasText, words, onAudio, onWords])

  const chip = recording ? (
    <StateChip tone="recording">{m['statements.spoken_state_recording']()}</StateChip>
  ) : finishing ? (
    <StateChip tone="working">{m['statements.spoken_working']()}</StateChip>
  ) : status && !status.available ? (
    <StateChip tone="needs">{status.installing ? m['statements.spoken_downloading']() : m['statements.spoken_state_needs']()}</StateChip>
  ) : status ? (
    <StateChip tone="ready">{m['statements.spoken_state_ready']()}</StateChip>
  ) : null

  const items = languages()

  return (
    <Field className="gap-3 rounded-lg border bg-card p-3">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <span className="flex size-7 items-center justify-center rounded-md bg-primary/10 text-primary">
            <HugeiconsIcon icon={Mic01Icon} className="size-4" />
          </span>
          <span className="text-sm font-medium">{m['statements.spoken_title']()}</span>
        </div>
        {chip}
      </div>
      <p className="text-xs text-muted-foreground">{m['statements.spoken_help']()}</p>

      {status && !status.available && (
        <div className="flex flex-col gap-2 rounded-md bg-warning/10 p-3 ring-1 ring-warning/25">
          <p className="text-xs">{m['statements.spoken_unavailable']()}</p>
          {status.installing ? (
            <Progress value={percent} className="gap-1.5">
              <span className="text-xs text-muted-foreground">{m['statements.spoken_downloading']()} {percent}%</span>
            </Progress>
          ) : (
            <div className="flex flex-wrap items-center gap-2">
              <Button
                type="button"
                size="sm"
                variant="secondary"
                onClick={async () => {
                  await api('/transcription/install', { method: 'POST' })
                  queryClient.invalidateQueries({ queryKey: ['transcription-status'] })
                }}
              >
                <HugeiconsIcon icon={Download04Icon} />
                {m['statements.spoken_download']()}
              </Button>
              <span className="text-xs text-muted-foreground">{m['statements.spoken_download_note']()}</span>
            </div>
          )}
          {status.installError && (
            <p className="flex items-start gap-1.5 text-xs text-destructive">
              <HugeiconsIcon icon={AlertCircleIcon} className="mt-px size-3.5 shrink-0" />
              {status.installError}
            </p>
          )}
        </div>
      )}

      <div className="flex flex-wrap items-center gap-2">
        <Select items={items} value={language} disabled={rec.state !== 'idle'} onValueChange={(v) => setLanguage(v as string)}>
          <SelectTrigger size="sm" className="min-w-32" aria-label={m['statements.spoken_language']()}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectGroup>
              {items.map((l) => (
                <SelectItem key={l.value} value={l.value}>
                  {l.label}
                </SelectItem>
              ))}
            </SelectGroup>
          </SelectContent>
        </Select>
        <Button type="button" size="sm" variant={recording ? 'destructive' : 'default'} disabled={starting || finishing || Boolean(rec.audio)} onClick={toggle}>
          <HugeiconsIcon icon={recording ? StopIcon : Mic01Icon} />
          {recording ? m['statements.spoken_stop']() : m['statements.spoken_record']()}
        </Button>
        {recording && <span className="text-xs text-muted-foreground">{m['statements.spoken_recording']()}</span>}
      </div>

      {rec.error && (
        <p className="flex items-start gap-1.5 rounded-md bg-destructive/10 p-2 text-xs text-destructive">
          <HugeiconsIcon icon={AlertCircleIcon} className="mt-px size-3.5 shrink-0" />
          {rec.error}
        </p>
      )}

      {(recording || rec.lines.length > 0 || rec.audio) && (
        <div className="flex flex-col gap-2">
          <p className="max-h-40 overflow-y-auto rounded-md bg-muted p-2 text-sm" aria-live="polite">
            {words || m['statements.spoken_no_words']()}
          </p>
          {rec.audio && (
            <>
              <audio controls src={audioUrl ?? undefined} className="w-full" />
              <p className="flex items-center gap-1.5 text-xs text-success">
                <HugeiconsIcon icon={CheckmarkCircle02Icon} className="size-3.5 shrink-0" />
                {m['statements.spoken_kept']()}
              </p>
              {words && !rec.error && (
                <Button type="button" size="sm" variant="outline" className="self-start" onClick={() => onWords(words)}>
                  {m['statements.spoken_use']()}
                </Button>
              )}
            </>
          )}
        </div>
      )}
    </Field>
  )
}
