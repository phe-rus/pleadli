import {
  ArrowRight01Icon,
  ArrowUp01Icon,
  Delete02Icon,
  File01Icon,
  FileAddIcon,
  FileScriptIcon,
  Folder01Icon,
  FolderAddIcon,
  GridViewIcon,
  Image01Icon,
  ListViewIcon,
  Pdf01Icon,
  Search01Icon,
  Undo02Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@pleadli/ui/dialog'
import { Input } from '@pleadli/ui/input'
import { cn } from '@pleadli/ui/lib/utils'
import { useCallback, useEffect, useRef, useState } from 'react'

/** One file or folder in the institution's records folder. */
export type FmEntry = {
  name: string
  path: string
  isFolder: boolean
  sizeBytes: number | null
  modifiedAt: number
  items: number | null
  /** The app keeps it in place: it can be opened but not renamed, moved or deleted here. */
  own: boolean
  record: { id: string; kind: string } | null
  mime: string | null
}
export type FmListing = { path: string; crumbs: { name: string; path: string }[]; entries: FmEntry[]; binItems: number }
export type FmBinEntry = { id: string; name: string; fromPath: string; isFolder: boolean; sizeBytes: number | null; deletedAt: number; expiresAt: number }

/** What the file manager needs from an app. Every call reads or changes the real records folder. */
export type FmClient = {
  list: (path: string) => Promise<FmListing>
  search: (query: string) => Promise<FmEntry[]>
  createFolder: (parent: string, name: string) => Promise<unknown>
  rename: (path: string, name: string) => Promise<unknown>
  move: (path: string, destination: string) => Promise<unknown>
  remove: (path: string) => Promise<unknown>
  addFiles: (folder: string, files: File[]) => Promise<{ added: number; failed: string[] }>
  bin: () => Promise<FmBinEntry[]>
  restore: (id: string) => Promise<unknown>
  purge: (id: string) => Promise<unknown>
  emptyBin: () => Promise<unknown>
}

export type FileManagerLabels = {
  title: string
  search: string
  newFolder: string
  newFolderTitle: string
  folderName: string
  addFiles: string
  listView: string
  iconView: string
  up: string
  bin: string
  emptyFolder: string
  noMatch: string
  name: string
  modified: string
  size: string
  open: string
  openRecord: string
  download: string
  rename: string
  renameTitle: string
  delete: string
  showFolder: string
  items: (n: number) => string
  create: string
  save: string
  cancel: string
  failed: string
  added: (n: number) => string
  deletedToBin: (name: string) => string
  binEmpty: string
  wasIn: (where: string) => string
  daysLeft: (n: number) => string
  restore: string
  restored: (name: string) => string
  deleteForever: string
  emptyBinAction: string
  emptyBinTitle: string
  emptyBinBody: string
  deleteForeverTitle: (name: string) => string
  deleteForeverBody: string
}

const DAY = 86_400_000
const formatSize = (b: number) => (b < 1024 ? `${b} B` : b < 1024 * 1024 ? `${(b / 1024).toFixed(1)} KB` : `${(b / (1024 * 1024)).toFixed(1)} MB`)

function iconFor(e: FmEntry) {
  if (e.isFolder) return Folder01Icon
  const m = e.mime ?? ''
  if (m.startsWith('image/')) return Image01Icon
  if (m === 'application/pdf') return Pdf01Icon
  if (m.startsWith('text/')) return FileScriptIcon
  return File01Icon
}

type Menu = { x: number; y: number; entry: FmEntry } | null

/**
 * A file manager over the institution's records folder, in the Finder / File Explorer manner: a path bar,
 * a gallery or a list, search, a menu on each item. It shows what is on disk and keeps nothing of its own.
 * The deleted items sit behind one button, kept 30 days.
 */
export function FileManager({
  client,
  labels,
  formatDate,
  onOpenFile,
  onOpenRecord,
  onDownload,
  onShowFolder,
}: {
  client: FmClient
  labels: FileManagerLabels
  formatDate: (ms: number) => string
  onOpenFile: (entry: FmEntry) => void
  /** Opens the record a folder stands for (the case) in its own workspace. */
  onOpenRecord?: (entry: FmEntry) => void
  onDownload?: (entry: FmEntry) => void
  onShowFolder?: (path: string) => void
}) {
  const [path, setPath] = useState('')
  const [binMode, setBinMode] = useState(false)
  const [listing, setListing] = useState<FmListing | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [view, setView] = useState<'list' | 'icons'>(() => (localStorage.getItem('library-view') === 'list' ? 'list' : 'icons'))
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<FmEntry[] | null>(null)
  const [picked, setPicked] = useState<string | null>(null)
  const [menu, setMenu] = useState<Menu>(null)
  const [rename, setRename] = useState<{ entry: FmEntry; name: string } | null>(null)
  const [making, setMaking] = useState<string | null>(null)
  const [note, setNote] = useState<string | null>(null)
  const [tick, setTick] = useState(0)
  const [dropOn, setDropOn] = useState<string | null>(null)
  const fileInput = useRef<HTMLInputElement>(null)

  const reload = useCallback(() => setTick((n) => n + 1), [])

  useEffect(() => {
    if (binMode) return
    let live = true
    client
      .list(path)
      .then((l) => live && (setListing(l), setError(null)))
      .catch((e) => live && setError(String(e?.message ?? e)))
    return () => {
      live = false
    }
  }, [client, path, binMode, tick])

  useEffect(() => {
    const q = query.trim()
    if (!q) return setFound(null)
    const t = setTimeout(() => client.search(q).then(setFound).catch(() => setFound([])), 180)
    return () => clearTimeout(t)
  }, [client, query, tick])

  useEffect(() => {
    if (!menu) return
    const close = () => setMenu(null)
    window.addEventListener('click', close)
    window.addEventListener('keydown', close)
    return () => {
      window.removeEventListener('click', close)
      window.removeEventListener('keydown', close)
    }
  }, [menu])

  useEffect(() => {
    if (!note) return
    const t = setTimeout(() => setNote(null), 4000)
    return () => clearTimeout(t)
  }, [note])

  const act = async (work: () => Promise<unknown>, said?: string) => {
    try {
      await work()
      if (said) setNote(said)
    } catch (e) {
      setNote(String((e as Error)?.message ?? e) || labels.failed)
    } finally {
      reload()
    }
  }

  const goto = (p: string) => {
    setBinMode(false)
    setQuery('')
    setPicked(null)
    setPath(p)
  }

  const open = (e: FmEntry) => (e.isFolder ? goto(e.path) : onOpenFile(e))

  const rows = found ?? listing?.entries ?? []
  const parent = path.includes('/') ? path.slice(0, path.lastIndexOf('/')) : ''
  const binItems = listing?.binItems ?? 0

  const addDropped = async (files: File[], folder: string) => {
    if (!files.length) return
    const r = await client.addFiles(folder, files).catch((e) => ({ added: 0, failed: [String(e?.message ?? e)] }))
    setNote(r.added ? labels.added(r.added) : (r.failed[0] ?? labels.failed))
    reload()
  }

  const itemProps = (e: FmEntry) => ({
    draggable: e.own,
    onDragStart: (ev: React.DragEvent) => ev.dataTransfer.setData('text/x-library-path', e.path),
    onDragOver: (ev: React.DragEvent) => {
      if (e.isFolder && !e.record && ev.dataTransfer.types.includes('text/x-library-path')) {
        ev.preventDefault()
        setDropOn(e.path)
      }
    },
    onDragLeave: () => setDropOn(null),
    onDrop: (ev: React.DragEvent) => {
      const from = ev.dataTransfer.getData('text/x-library-path')
      setDropOn(null)
      if (from && e.isFolder && !e.record && from !== e.path) {
        ev.preventDefault()
        ev.stopPropagation()
        void act(() => client.move(from, e.path))
      }
    },
    onClick: () => setPicked(e.path),
    onDoubleClick: () => open(e),
    onKeyDown: (ev: React.KeyboardEvent) => ev.key === 'Enter' && open(e),
    onContextMenu: (ev: React.MouseEvent) => {
      ev.preventDefault()
      setPicked(e.path)
      setMenu({ x: ev.clientX, y: ev.clientY, entry: e })
    },
  })

  return (
    <div
      className="flex min-h-[28rem] flex-col gap-3"
      onDragOver={(e) => e.dataTransfer.types.includes('Files') && e.preventDefault()}
      onDrop={(e) => {
        if (e.dataTransfer.files.length && !binMode) {
          e.preventDefault()
          void addDropped([...e.dataTransfer.files], path)
        }
      }}
    >
      {binMode ? (
        <Bin client={client} labels={labels} formatDate={formatDate} tick={tick} reload={reload} act={act} onBack={() => goto('')} />
      ) : (
        <>
          <div className="flex items-center gap-2">
            <Button size="icon-sm" variant="ghost" aria-label={labels.up} title={labels.up} disabled={!path} onClick={() => goto(parent)}>
              <HugeiconsIcon icon={ArrowUp01Icon} />
            </Button>
            <nav aria-label={labels.title} className="flex min-w-0 flex-1 items-center gap-1 overflow-hidden text-sm whitespace-nowrap">
              <button type="button" className="shrink-0 rounded px-1.5 py-0.5 hover:bg-foreground/[0.06]" onClick={() => goto('')}>
                {labels.title}
              </button>
              {listing?.crumbs.map((c, i) => (
                <span key={c.path} className={cn('flex items-center gap-1', i === listing.crumbs.length - 1 ? 'min-w-0' : 'shrink-0')}>
                  <HugeiconsIcon icon={ArrowRight01Icon} className="size-3.5 shrink-0 text-muted-foreground" />
                  <button type="button" className="truncate rounded px-1.5 py-0.5 hover:bg-foreground/[0.06]" onClick={() => goto(c.path)}>
                    {c.name}
                  </button>
                </span>
              ))}
            </nav>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <label className="flex h-8 min-w-48 flex-1 items-center gap-2 rounded-lg bg-foreground/[0.045] px-2.5 text-muted-foreground focus-within:ring-2 focus-within:ring-ring/50">
              <HugeiconsIcon icon={Search01Icon} className="size-4 shrink-0" />
              <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder={labels.search} aria-label={labels.search} className="min-w-0 flex-1 bg-transparent text-sm text-foreground outline-none placeholder:text-muted-foreground" />
            </label>
            <Button size="sm" variant="secondary" onClick={() => setMaking('')}>
              <HugeiconsIcon icon={FolderAddIcon} data-icon="inline-start" />
              {labels.newFolder}
            </Button>
            <Button size="sm" variant="secondary" disabled={!path} onClick={() => fileInput.current?.click()}>
              <HugeiconsIcon icon={FileAddIcon} data-icon="inline-start" />
              {labels.addFiles}
            </Button>
            <input ref={fileInput} type="file" multiple hidden onChange={(e) => { void addDropped([...(e.target.files ?? [])], path); e.target.value = '' }} />
            {binItems > 0 && (
              <Button size="sm" variant="ghost" onClick={() => { setBinMode(true); setQuery('') }}>
                <HugeiconsIcon icon={Delete02Icon} data-icon="inline-start" />
                {labels.bin}
                <span className="text-muted-foreground tabular-nums">{binItems}</span>
              </Button>
            )}
            <div className="flex rounded-lg bg-foreground/[0.05] p-0.5">
              {(['icons', 'list'] as const).map((v) => (
                <button key={v} type="button" aria-label={v === 'list' ? labels.listView : labels.iconView} title={v === 'list' ? labels.listView : labels.iconView} aria-pressed={view === v} onClick={() => { setView(v); localStorage.setItem('library-view', v) }} className={cn('grid size-7 place-items-center rounded-md', view === v ? 'bg-background shadow-sm' : 'text-muted-foreground')}>
                  <HugeiconsIcon icon={v === 'list' ? ListViewIcon : GridViewIcon} className="size-4" />
                </button>
              ))}
            </div>
          </div>

          {note && (
            <p role="status" className="rounded-lg bg-foreground/[0.05] px-3 py-2 text-[0.8125rem]" onClick={() => setNote(null)}>
              {note}
            </p>
          )}
          {error && <p className="text-sm text-destructive">{error}</p>}

          {rows.length === 0 && listing ? (
            <p className="py-10 text-center text-sm text-muted-foreground">{found ? labels.noMatch : labels.emptyFolder}</p>
          ) : view === 'list' ? (
            <div className="overflow-hidden rounded-xl bg-card ring-1 ring-border/70">
              <div className="grid grid-cols-[minmax(0,1fr)_9rem_6rem] gap-3 border-b px-3.5 py-2 text-xs text-muted-foreground">
                <span>{labels.name}</span>
                <span>{labels.modified}</span>
                <span>{labels.size}</span>
              </div>
              {rows.map((e) => (
                <div
                  key={e.path}
                  role="row"
                  tabIndex={0}
                  {...itemProps(e)}
                  className={cn('grid cursor-default grid-cols-[minmax(0,1fr)_9rem_6rem] items-center gap-3 px-3.5 py-2 text-sm outline-none focus-visible:bg-foreground/[0.06]', dropOn === e.path ? 'bg-primary/20' : picked === e.path ? 'bg-primary/10' : 'odd:bg-foreground/[0.02] hover:bg-foreground/[0.05]')}
                >
                  <span className="flex min-w-0 items-center gap-3">
                    <HugeiconsIcon icon={iconFor(e)} className={cn('size-5 shrink-0', e.isFolder ? 'text-primary/80' : 'text-muted-foreground')} />
                    <span className="truncate">{e.name}</span>
                  </span>
                  <span className="text-muted-foreground tabular-nums">{e.modifiedAt ? formatDate(e.modifiedAt) : ''}</span>
                  <span className="text-muted-foreground tabular-nums">{e.isFolder ? (e.items != null ? labels.items(e.items) : '') : e.sizeBytes != null ? formatSize(e.sizeBytes) : ''}</span>
                </div>
              ))}
            </div>
          ) : (
            <div className="grid grid-cols-[repeat(auto-fill,minmax(8.5rem,1fr))] gap-3">
              {rows.map((e) => (
                <button
                  key={e.path}
                  type="button"
                  {...itemProps(e)}
                  className={cn('flex flex-col items-center gap-1.5 rounded-xl p-3 text-center text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50', dropOn === e.path ? 'bg-primary/20 ring-2 ring-primary/60' : picked === e.path ? 'bg-primary/10' : 'hover:bg-foreground/[0.05]')}
                >
                  <HugeiconsIcon icon={iconFor(e)} className={cn('size-12', e.isFolder ? 'text-primary/80' : 'text-muted-foreground')} strokeWidth={1.25} />
                  <span className="line-clamp-2 break-words">{e.name}</span>
                  {e.isFolder && e.items != null && <span className="-mt-1 text-xs text-muted-foreground">{labels.items(e.items)}</span>}
                </button>
              ))}
            </div>
          )}
        </>
      )}

      {menu && (
        <div role="menu" style={{ left: Math.min(menu.x, window.innerWidth - 200), top: Math.min(menu.y, window.innerHeight - 240) }} className="fixed z-50 flex w-48 flex-col rounded-xl bg-popover p-1 text-sm shadow-lg ring-1 ring-border" onClick={(e) => e.stopPropagation()}>
          <MenuItem onClick={() => { open(menu.entry); setMenu(null) }}>{labels.open}</MenuItem>
          {menu.entry.record && onOpenRecord && <MenuItem onClick={() => { onOpenRecord(menu.entry); setMenu(null) }}>{labels.openRecord}</MenuItem>}
          {onDownload && <MenuItem onClick={() => { onDownload(menu.entry); setMenu(null) }}>{labels.download}</MenuItem>}
          {onShowFolder && menu.entry.isFolder && <MenuItem onClick={() => { onShowFolder(menu.entry.path); setMenu(null) }}>{labels.showFolder}</MenuItem>}
          {menu.entry.own && <MenuItem onClick={() => { setRename({ entry: menu.entry, name: menu.entry.name }); setMenu(null) }}>{labels.rename}</MenuItem>}
          {menu.entry.own && (
            <MenuItem destructive onClick={() => { const e = menu.entry; setMenu(null); void act(() => client.remove(e.path), labels.deletedToBin(e.name)) }}>{labels.delete}</MenuItem>
          )}
        </div>
      )}

      <Dialog open={making != null} onOpenChange={(o) => !o && setMaking(null)}>
        <DialogContent>
          <form onSubmit={(e) => { e.preventDefault(); const n = making; setMaking(null); if (n?.trim()) void act(() => client.createFolder(path, n)) }}>
            <DialogHeader>
              <DialogTitle>{labels.newFolderTitle}</DialogTitle>
            </DialogHeader>
            <Input autoFocus value={making ?? ''} onChange={(e) => setMaking(e.target.value)} placeholder={labels.folderName} aria-label={labels.folderName} className="my-3" />
            <DialogFooter>
              <Button type="button" size="sm" variant="secondary" onClick={() => setMaking(null)}>{labels.cancel}</Button>
              <Button type="submit" size="sm">{labels.create}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog open={rename != null} onOpenChange={(o) => !o && setRename(null)}>
        <DialogContent>
          {rename && (
            <form onSubmit={(e) => { e.preventDefault(); const r = rename; setRename(null); void act(() => client.rename(r.entry.path, r.name)) }}>
              <DialogHeader>
                <DialogTitle>{labels.renameTitle}</DialogTitle>
              </DialogHeader>
              <Input autoFocus value={rename.name} onChange={(e) => setRename({ ...rename, name: e.target.value })} aria-label={labels.name} className="my-3" />
              <DialogFooter>
                <Button type="button" size="sm" variant="secondary" onClick={() => setRename(null)}>{labels.cancel}</Button>
                <Button type="submit" size="sm">{labels.save}</Button>
              </DialogFooter>
            </form>
          )}
        </DialogContent>
      </Dialog>
    </div>
  )
}

function MenuItem({ children, onClick, destructive }: { children: React.ReactNode; onClick: () => void; destructive?: boolean }) {
  return (
    <button type="button" role="menuitem" onClick={onClick} className={cn('rounded-lg px-2.5 py-1.5 text-left hover:bg-foreground/[0.06]', destructive && 'text-destructive')}>
      {children}
    </button>
  )
}

/** What was deleted: kept 30 days, put back where it was, or deleted for good. */
function Bin({ client, labels, formatDate, tick, reload, act, onBack }: { client: FmClient; labels: FileManagerLabels; formatDate: (ms: number) => string; tick: number; reload: () => void; act: (work: () => Promise<unknown>, said?: string) => Promise<void>; onBack: () => void }) {
  const [items, setItems] = useState<FmBinEntry[]>([])
  const [forever, setForever] = useState<FmBinEntry | 'all' | null>(null)
  useEffect(() => {
    client.bin().then(setItems).catch(() => setItems([]))
  }, [client, tick])
  const left = (e: FmBinEntry) => Math.max(1, Math.ceil((e.expiresAt - Date.now()) / DAY))
  return (
    <div className="flex flex-col gap-3" aria-label={labels.bin}>
      <div className="flex items-center gap-2">
        <Button size="icon-sm" variant="ghost" aria-label={labels.up} onClick={onBack}>
          <HugeiconsIcon icon={ArrowUp01Icon} />
        </Button>
        <h2 className="flex-1 text-base font-medium">{labels.bin}</h2>
        <Button size="sm" variant="destructive" disabled={items.length === 0} onClick={() => setForever('all')}>
          <HugeiconsIcon icon={Delete02Icon} data-icon="inline-start" />
          {labels.emptyBinAction}
        </Button>
      </div>
      {items.length === 0 ? (
        <p className="py-10 text-center text-sm text-muted-foreground">{labels.binEmpty}</p>
      ) : (
        <div className="overflow-hidden rounded-xl bg-card ring-1 ring-border/70">
          {items.map((e) => (
            <div key={e.id} className="grid grid-cols-[minmax(0,1fr)_9rem_6rem_auto] items-center gap-3 px-3.5 py-2 text-sm odd:bg-foreground/[0.02]">
              <span className="flex min-w-0 items-center gap-3">
                <HugeiconsIcon icon={e.isFolder ? Folder01Icon : File01Icon} className="size-5 shrink-0 text-muted-foreground" />
                <span className="flex min-w-0 flex-col">
                  <span className="truncate">{e.name}</span>
                  <span className="truncate text-xs text-muted-foreground">{labels.wasIn(e.fromPath || labels.title)}{e.sizeBytes != null ? ` · ${formatSize(e.sizeBytes)}` : ''}</span>
                </span>
              </span>
              <span className="text-muted-foreground tabular-nums">{formatDate(e.deletedAt)}</span>
              <span className="text-muted-foreground">{labels.daysLeft(left(e))}</span>
              <span className="flex gap-1">
                <Button size="sm" variant="secondary" onClick={() => void act(() => client.restore(e.id), labels.restored(e.name))}>
                  <HugeiconsIcon icon={Undo02Icon} data-icon="inline-start" />
                  {labels.restore}
                </Button>
                <Button size="sm" variant="ghost" className="text-destructive" onClick={() => setForever(e)}>{labels.deleteForever}</Button>
              </span>
            </div>
          ))}
        </div>
      )}
      <Dialog open={forever != null} onOpenChange={(o) => !o && setForever(null)}>
        <DialogContent>
          {forever && (
            <>
              <DialogHeader>
                <DialogTitle>{forever === 'all' ? labels.emptyBinTitle : labels.deleteForeverTitle(forever.name)}</DialogTitle>
                <DialogDescription>{forever === 'all' ? labels.emptyBinBody : labels.deleteForeverBody}</DialogDescription>
              </DialogHeader>
              <DialogFooter>
                <Button type="button" size="sm" variant="secondary" onClick={() => setForever(null)}>{labels.cancel}</Button>
                <Button type="button" size="sm" variant="destructive" onClick={() => { const t = forever; setForever(null); void act(() => (t === 'all' ? client.emptyBin() : client.purge(t.id))).then(reload) }}>{labels.deleteForever}</Button>
              </DialogFooter>
            </>
          )}
        </DialogContent>
      </Dialog>
    </div>
  )
}
