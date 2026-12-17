import { useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, useNavigate, useParams } from '@tanstack/react-router'
import { FileText, Pin, Plus } from 'lucide-react'
import {
  DocumentItemRow,
  KindBadge,
  StatusBadge,
} from '@/features/document/document-shared'
import {
  DOCUMENTS_KEY,
  documentItemsQuery,
  documentsQuery,
} from '@/entities/document/document-queries'
import { timeAgo } from '@/entities/issue/time-ago'
import {
  api,
  dataOrThrow,
  fieldMessage,
  type DocumentFilter,
  type DocumentKind,
  type DocumentStatus,
} from '@/shared/api/client'
import { useReadOnly } from '@/shared/lib/read-only'
import { toast } from '@/shared/lib/toast'
import { Badge } from '@/shared/ui/badge'
import { Button } from '@/shared/ui/button'
import { Input } from '@/shared/ui/input'
import { LoadFailed } from '@/shared/ui/load-failed'
import { NativeSelect } from '@/shared/ui/native-select'
import { Skeleton } from '@/shared/ui/skeleton'

const KINDS: { value: DocumentKind; label: string; title: string }[] = [
  { value: 'plan', label: 'Plan', title: 'Untitled plan' },
  { value: 'meeting', label: 'Meeting notes', title: 'Meeting notes' },
  { value: 'adr', label: 'ADR', title: 'ADR' },
  { value: 'document', label: 'Document', title: 'Untitled document' },
]

const STATUSES: DocumentStatus[] = [
  'draft',
  'proposed',
  'accepted',
  'deprecated',
  'superseded',
  'archived',
]

const DocumentRows = ({ projectKey }: { projectKey: string }) => {
  const [q, setQ] = useState('')
  const [kind, setKind] = useState<DocumentKind | ''>('')
  const [status, setStatus] = useState<DocumentStatus | ''>('')
  const filter: DocumentFilter = {
    ...(q.trim() ? { q: q.trim() } : {}),
    ...(kind ? { kind } : {}),
    ...(status ? { status } : {}),
    limit: 50,
  }
  const documents = useQuery(documentsQuery(projectKey, filter))
  return (
    <>
      <div className='flex flex-wrap items-center gap-2'>
        <Input
          aria-label='Search documents'
          placeholder='Search title or body…'
          className='h-11 w-full sm:w-64 md:h-9'
          value={q}
          onChange={(event) => setQ(event.target.value)}
        />
        <NativeSelect
          aria-label='Kind'
          value={kind}
          onChange={(event) => setKind(event.target.value as DocumentKind | '')}
        >
          <option value=''>All kinds</option>
          {KINDS.map((each) => (
            <option key={each.value} value={each.value}>
              {each.label}
            </option>
          ))}
        </NativeSelect>
        <NativeSelect
          aria-label='Status'
          value={status}
          onChange={(event) =>
            setStatus(event.target.value as DocumentStatus | '')
          }
        >
          <option value=''>All statuses</option>
          {STATUSES.map((each) => (
            <option key={each} value={each}>
              {each}
            </option>
          ))}
        </NativeSelect>
      </div>
      {documents.isPending ? (
        <div
          className='grid gap-2'
          role='status'
          aria-label='Loading documents'
        >
          <Skeleton className='h-14' />
          <Skeleton className='h-14' />
        </div>
      ) : documents.isError ? (
        <LoadFailed
          message="Couldn't load documents."
          onRetry={() => void documents.refetch()}
        />
      ) : (documents.data?.items.length ?? 0) === 0 ? (
        <p className='text-sm text-muted-foreground'>
          No documents yet. Start a plan, meeting notes or an ADR.
        </p>
      ) : (
        <ul className='grid divide-y rounded-md border'>
          {documents.data!.items.map((doc) => (
            <li key={doc.id}>
              <Link
                to='/p/$key/documents/$id'
                params={{ key: projectKey, id: String(doc.id) }}
                className='flex flex-wrap items-center gap-x-2 gap-y-1 px-3 py-2.5 hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none'
              >
                <span aria-hidden='true' className='text-base'>
                  {doc.icon ?? (
                    <FileText className='size-4 text-muted-foreground' />
                  )}
                </span>
                <span className='min-w-0 flex-1 truncate text-sm font-medium'>
                  {doc.title}
                </span>
                {doc.pinned && (
                  <Pin
                    className='size-3.5 shrink-0 text-muted-foreground'
                    aria-label='Pinned'
                  />
                )}
                <KindBadge kind={doc.kind} />
                <StatusBadge status={doc.status} />
                {doc.date && (
                  <Badge variant='outline' className='shrink-0 tabular-nums'>
                    {doc.date}
                  </Badge>
                )}
                {doc.issue_key && (
                  <Badge variant='outline' className='shrink-0'>
                    {doc.issue_key}
                  </Badge>
                )}
                {doc.labels.slice(0, 3).map((label) => (
                  <Badge key={label} variant='secondary' className='shrink-0'>
                    {label}
                  </Badge>
                ))}
                <span className='w-full truncate text-xs text-muted-foreground sm:w-auto sm:flex-none'>
                  {doc.author_name} · updated {timeAgo(doc.updated_at)}
                  {doc.excerpt ? ` — ${doc.excerpt}` : ''}
                </span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </>
  )
}

const ActionItems = ({ projectKey }: { projectKey: string }) => {
  const locked = Boolean(useReadOnly())
  const queryClient = useQueryClient()
  const items = useQuery(documentItemsQuery(projectKey, { open: true }))
  const convert = useMutation({
    mutationFn: async (item: { document_id: number; id: number }) =>
      dataOrThrow(
        await api.POST(
          '/api/projects/{key}/documents/{id}/items/{item_id}/convert',
          {
            params: {
              path: { key: projectKey, id: item.document_id, item_id: item.id },
            },
            body: {},
          }
        )
      ),
    onSuccess: () => {
      toast.success('Action item converted to a ticket.')
      void queryClient.invalidateQueries({ queryKey: DOCUMENTS_KEY })
    },
    onError: (error) => toast.error(fieldMessage(error)),
  })
  const today = new Date().toISOString().slice(0, 10)
  const list = items.data ?? []
  const groups: { heading: string; rows: typeof list }[] = [
    {
      heading: 'Overdue',
      rows: list.filter((item) => item.due_date && item.due_date < today),
    },
    {
      heading: 'Open follow-ups',
      rows: list.filter((item) => !item.due_date || item.due_date >= today),
    },
  ]
  if (items.isPending)
    return (
      <div
        className='grid gap-2'
        role='status'
        aria-label='Loading action items'
      >
        <Skeleton className='h-12' />
      </div>
    )
  if (items.isError)
    return (
      <LoadFailed
        message="Couldn't load action items."
        onRetry={() => void items.refetch()}
      />
    )
  return (
    <div className='grid gap-4'>
      {groups.map(
        (group) =>
          group.rows.length > 0 && (
            <section
              key={group.heading}
              aria-label={group.heading}
              className='grid gap-2'
            >
              <h2 className='text-sm font-semibold text-muted-foreground'>
                {group.heading}
              </h2>
              <ul className='grid divide-y rounded-md border'>
                {group.rows.map((item) => (
                  <DocumentItemRow
                    key={item.id}
                    projectKey={projectKey}
                    item={item}
                    canConvert={!locked}
                    converting={convert.isPending}
                    onConvert={() =>
                      convert.mutate({
                        document_id: item.document_id,
                        id: item.id,
                      })
                    }
                    showDocument
                  />
                ))}
              </ul>
            </section>
          )
      )}
      {list.length === 0 && (
        <p className='text-sm text-muted-foreground'>
          No open action items. Checklist lines in a document —{' '}
          <code>- [ ] Send the summary · due 2026-12-20</code> — land here.
        </p>
      )}
    </div>
  )
}

/** D70/D71: the project's plans, ADRs, meeting notes and other documents, and the open
 * action items they carry. */
export const DocumentsPage = () => {
  const { key } = useParams({ from: '/_authenticated/p/$key/documents/' })
  const locked = Boolean(useReadOnly())
  const navigate = useNavigate()
  const queryClient = useQueryClient()
  const [view, setView] = useState<'documents' | 'items'>('documents')
  const create = useMutation({
    mutationFn: async (kind: (typeof KINDS)[number]) =>
      dataOrThrow(
        await api.POST('/api/projects/{key}/documents', {
          params: { path: { key } },
          body: { title: kind.title, kind: kind.value },
        })
      ),
    onSuccess: (document) => {
      void queryClient.invalidateQueries({ queryKey: DOCUMENTS_KEY })
      void navigate({
        to: '/p/$key/documents/$id',
        params: { key, id: String(document.id) },
        search: { edit: true },
      })
    },
    onError: (error) => toast.error(fieldMessage(error)),
  })
  return (
    <div className='mx-auto flex w-full max-w-[68.75rem] flex-col gap-4 px-4 py-4 sm:px-6'>
      <div className='flex flex-wrap items-center gap-2'>
        <h1 className='flex-1 text-xl font-semibold tracking-tight'>
          Documents
        </h1>
        <div
          role='group'
          aria-label='Documents view'
          className='inline-flex rounded-md border p-0.5'
        >
          {(['documents', 'items'] as const).map((each) => (
            <Button
              key={each}
              type='button'
              variant={view === each ? 'secondary' : 'ghost'}
              size='sm'
              className='h-8'
              aria-pressed={view === each}
              onClick={() => setView(each)}
            >
              {each === 'documents' ? 'Documents' : 'Action items'}
            </Button>
          ))}
        </div>
        {!locked &&
          KINDS.map((kind) => (
            <Button
              key={kind.value}
              type='button'
              variant='outline'
              disabled={create.isPending}
              onClick={() => create.mutate(kind)}
            >
              <Plus />
              {kind.label}
            </Button>
          ))}
      </div>
      {view === 'documents' ? (
        <DocumentRows projectKey={key} />
      ) : (
        <ActionItems projectKey={key} />
      )}
    </div>
  )
}
