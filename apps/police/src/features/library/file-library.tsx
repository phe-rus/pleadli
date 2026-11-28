import * as m from '@/paraglide/messages'
import { FileView, FileViewer } from '@/components/file-viewer'
import { api } from '@/lib/api'
import { format } from '@/lib/date'
import { downloadPath, saidSaved } from '@/lib/downloads'
import { FileManager, type FmClient, type FmEntry, type FileManagerLabels } from '@pleadli/shell/view'
import { useNavigate } from '@tanstack/react-router'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { useMemo, useState } from 'react'

const post = (path: string, body: unknown) => api(path, { method: 'POST', body: JSON.stringify(body) })
const q = encodeURIComponent

const client: FmClient = {
  list: (path) => api(`/library?path=${q(path)}`),
  search: (query) => api(`/library/search?q=${q(query)}`),
  createFolder: (parent, name) => post('/library/folders', { parent, name }),
  rename: (path, name) => post('/library/rename', { path, name }),
  move: (path, destination) => post('/library/move', { path, destination }),
  remove: (path) => post('/library/delete', { path }),
  bin: () => api('/library/bin'),
  restore: (id) => post('/library/restore', { id }),
  purge: (id) => post('/library/purge', { id }),
  emptyBin: () => post('/library/bin/empty', {}),
  async addFiles(folder, files) {
    const failed: string[] = []
    let added = 0
    for (const file of files) {
      try {
        const dataBase64 = await new Promise<string>((resolve, reject) => {
          const r = new FileReader()
          r.onload = () => resolve(String(r.result))
          r.onerror = () => reject(r.error)
          r.readAsDataURL(file)
        })
        await post('/library/files', { folder, fileName: file.name, dataBase64 })
        added += 1
      } catch (e) {
        failed.push(e instanceof Error ? e.message : file.name)
      }
    }
    return { added, failed }
  },
}


/** The Library: the station's own folder in Documents, as a file manager. */
export function PoliceLibrary() {
  const navigate = useNavigate()
  const [viewing, setViewing] = useState<FmEntry | null>(null)
  const labels: FileManagerLabels = useMemo(
    () => ({
      title: m['nav.library'](),
      search: m['library.search'](),
      newFolder: m['library.new_folder'](),
      newFolderTitle: m['library.new_folder_title'](),
      folderName: m['library.name_label'](),
      addFiles: m['library.add_files'](),
      listView: m['library.view_list'](),
      iconView: m['library.view_grid'](),
      up: m['library.up'](),
      bin: m['library.bin'](),
      emptyFolder: m['library.empty'](),
      noMatch: m['files.no_match']({ query: '' }),
      name: m['library.name'](),
      modified: m['library.modified'](),
      size: m['library.size'](),
      open: m['library.open'](),
      openRecord: m['files.open_case'](),
      download: m['library.download'](),
      rename: m['library.rename'](),
      renameTitle: m['library.rename_title'](),
      delete: m['library.delete'](),
      showFolder: m['library.show_folder'](),
      items: (n) => (n === 1 ? m['files.items_one']() : m['files.items']({ count: n })),
      create: m['library.create'](),
      save: m['library.save'](),
      cancel: m['library.cancel'](),
      failed: m['library.failed'](),
      added: (n) => (n === 1 ? m['library.added_one']() : m['library.added']({ count: n })),
      deletedToBin: (name) => m['library.moved_to_bin']({ name }),
      binEmpty: m['library.bin_empty'](),
      wasIn: (where) => m['library.was_in']({ where }),
      daysLeft: (n) => (n === 1 ? m['library.day_left']() : m['library.days_left']({ count: n })),
      restore: m['library.restore'](),
      restored: (name) => m['library.restored']({ name }),
      deleteForever: m['library.delete_forever'](),
      emptyBinAction: m['library.empty_bin'](),
      emptyBinTitle: m['library.empty_bin_title'](),
      emptyBinBody: m['library.empty_bin_body'](),
      deleteForeverTitle: (name) => m['library.delete_title']({ name }),
      deleteForeverBody: m['library.delete_file'](),
    }),
    [],
  )

  const openRecord = (e: FmEntry) => {
    if (e.record?.kind === 'cases') void navigate({ to: '/investigations/$caseId', params: { caseId: e.record.id } })
    else if (e.record?.kind === 'people') void navigate({ to: '/search/people/$personId', params: { personId: e.record.id } })
  }

  const download = isTauri()
    ? async (e: FmEntry) => {
        const target = await downloadPath(e.isFolder ? `${e.name}.zip` : e.name)
        await invoke('library_export', { path: e.path, destinationPath: target })
        saidSaved(target)
      }
    : undefined

  const show = isTauri()
    ? async (path: string) => {
        const root = ((await api('/records')) as { path: string }).path
        const { revealItemInDir } = await import('@tauri-apps/plugin-opener')
        await revealItemInDir(`${root}/${path}`)
      }
    : undefined

  return (
    <>
      <FileManager client={client} labels={labels} formatDate={(ms) => format(ms, 'd MMM yyyy')} onOpenFile={setViewing} onOpenRecord={openRecord} onDownload={download} onShowFolder={show} />
      <FileViewer open={viewing != null} onOpenChange={(o) => !o && setViewing(null)} title={viewing?.name ?? ''}>
        {viewing && (
          <FileView
            name={viewing.name}
            mime={viewing.mime}
            queryKey={['library', 'file', viewing.path, viewing.modifiedAt]}
            load={async () => {
              const f = (await api(`/library/file?path=${q(viewing.path)}`)) as { mime: string | null; dataBase64: string }
              // The header at the top of a paper (its id and record) is for the app, not for the reader.
              if (f.mime === 'text/markdown') {
                const text = new TextDecoder().decode(Uint8Array.from(atob(f.dataBase64), (c) => c.charCodeAt(0)))
                const plain = text.replace(/^---\n[\s\S]*?\n---\n+/, '')
                return `data:text/markdown;base64,${btoa(String.fromCharCode(...new TextEncoder().encode(plain)))}`
              }
              return `data:${f.mime ?? 'application/octet-stream'};base64,${f.dataBase64}`
            }}
            className="min-h-0 flex-1"
          />
        )}
      </FileViewer>
    </>
  )
}
