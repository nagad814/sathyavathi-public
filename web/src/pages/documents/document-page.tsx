import { useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, useNavigate, useParams, useSearch } from '@tanstack/react-router'
import {
  ChevronRight,
  FileText,
  History,
  Pencil,
  Pin,
  Trash2,
} from 'lucide-react'
import {
  DocumentItemRow,
  KindBadge,
  StatusBadge,
} from '@/features/document/document-shared'
import { MarkdownView } from '@/features/rich-text/lazy-markdown-view'
import { RichTextField } from '@/features/rich-text/rich-text-field'
import {
  DOCUMENTS_KEY,
  documentQuery,
  documentSprintsQuery,
  documentsQuery,
  revisionQuery,
  revisionsQuery,
} from '@/entities/document/document-queries'
import { timeAgo } from '@/entities/issue/time-ago'
import { projectQuery, membersQuery } from '@/entities/project/project-queries'
import { sessionQuery } from '@/entities/session/session-query'
import {
  api,
  dataOrThrow,
  fieldMessage,
  okOrThrow,
  type DocumentKind,
  type DocumentStatus,
  type UpdateDocument,
} from '@/shared/api/client'
import { useReadOnly } from '@/shared/lib/read-only'
import { toast } from '@/shared/lib/toast'
import { cn } from '@/shared/lib/utils'
import { Button } from '@/shared/ui/button'
import { Input } from '@/shared/ui/input'
import { Label } from '@/shared/ui/label'
import { LoadFailed } from '@/shared/ui/load-failed'
import { NativeSelect } from '@/shared/ui/native-select'
import { Skeleton } from '@/shared/ui/skeleton'

const KINDS: DocumentKind[] = ['plan', 'adr', 'meeting', 'document']
const STATUSES: DocumentStatus[] = [
  'draft',
  'proposed',
  'accepted',
  'deprecated',
  'superseded',
  'archived',
]

const Property = ({
  label,
  children,
}: {
  label: string
  children: React.ReactNode
}) => (
  <div className='grid gap-1'>
    <Label className='text-xs text-muted-foreground'>{label}</Label>
    {children}
  </div>
)

/** D70/D71: one document as its readers meet it (Linear-style properties beside a rendered
 * body) and as its author edits it; checklist lines are action items that convert to
 * tickets and then report their live status back here. */
export const DocumentPage = () => {
  const { key, id: idParam } = useParams({
    from: '/_authenticated/p/$key/documents/$id',
  })
  const id = Number(idParam)
  const search = useSearch({ from: '/_authenticated/p/$key/documents/$id' })
  const navigate = useNavigate()
  const queryClient = useQueryClient()
  const locked = Boolean(useReadOnly())
  const document = useQuery(documentQuery(key, id))
  const members = useQuery(membersQuery(key))
  const me = useQuery(sessionQuery).data
  const role = useQuery(projectQuery(key)).data?.role ?? 'member'
  const sprints = useQuery(documentSprintsQuery(key))
  const all = useQuery(documentsQuery(key, { limit: 200 }))
  const revisions = useQuery(revisionsQuery(key, id))
  const [editingOverride, setEditingOverride] = useState<boolean | null>(null)
  const [draftTitle, setDraftTitle] = useState<string | null>(null)
  const [draftBody, setDraftBody] = useState<string | null>(null)
  const [issueDraft, setIssueDraft] = useState<string | null>(null)
  const [labelsDraft, setLabelsDraft] = useState<string | null>(null)
  const [iconDraft, setIconDraft] = useState<string | null>(null)
  const [viewingRevision, setViewingRevision] = useState<number | null>(null)
  const [confirmDelete, setConfirmDelete] = useState(false)
  const revision = useQuery({
    ...revisionQuery(key, id, viewingRevision ?? 0),
    enabled: viewingRevision !== null,
  })

  const invalidate = () =>
    void queryClient.invalidateQueries({ queryKey: DOCUMENTS_KEY })

  const patch = useMutation({
    mutationFn: async (body: UpdateDocument) =>
      dataOrThrow(
        await api.PATCH('/api/projects/{key}/documents/{id}', {
          params: { path: { key, id } },
          body,
        })
      ),
    onSuccess: invalidate,
    onError: (error) => toast.error(fieldMessage(error)),
  })

  const saveDraft = async () => {
    const doc = document.data
    if (!doc) return
    try {
      await patch.mutateAsync({
        title: draftTitle ?? doc.title,
        body: draftBody ?? doc.body,
      })
    } catch {
      // onError has shown the message; keep the editor open with the draft.
      return
    }
    setDraftTitle(null)
    setDraftBody(null)
    setEditingOverride(false)
  }

  const convert = useMutation({
    mutationFn: async (itemId: number) =>
      dataOrThrow(
        await api.POST(
          '/api/projects/{key}/documents/{id}/items/{item_id}/convert',
          {
            params: { path: { key, id, item_id: itemId } },
            body: {},
          }
        )
      ),
    onSuccess: () => {
      toast.success('Action item converted to a ticket.')
      invalidate()
    },
    onError: (error) => toast.error(fieldMessage(error)),
  })

  const restore = useMutation({
    mutationFn: async (revisionId: number) =>
      dataOrThrow(
        await api.POST(
          '/api/projects/{key}/documents/{id}/revisions/{revision_id}/restore',
          { params: { path: { key, id, revision_id: revisionId } } }
        )
      ),
    onSuccess: () => {
      toast.success('This version is live again.')
      setViewingRevision(null)
      invalidate()
    },
    onError: (error) => toast.error(fieldMessage(error)),
  })

  const remove = useMutation({
    mutationFn: async () =>
      okOrThrow(
        await api.DELETE('/api/projects/{key}/documents/{id}', {
          params: { path: { key, id } },
        })
      ),
    onSuccess: async () => {
      invalidate()
      await navigate({ to: '/p/$key/documents', params: { key } })
    },
    onError: (error) => toast.error(fieldMessage(error)),
  })

  if (document.isPending)
    return (
      <div
        className='mx-auto grid w-full max-w-[68.75rem] gap-3 px-4 py-4 sm:px-6'
        role='status'
        aria-label='Loading document'
      >
        <Skeleton className='h-8 w-2/3' />
        <Skeleton className='h-64' />
      </div>
    )
  if (document.isError || !document.data)
    return (
      <div className='mx-auto w-full max-w-[68.75rem] px-4 py-4 sm:px-6'>
        <LoadFailed
          message="Couldn't load this document."
          onRetry={() => void document.refetch()}
        />
      </div>
    )

  const doc = document.data
  const canEdit = !locked && (me?.id === doc.author_id || role === 'admin')
  // A freshly created document lands in the editor (D70).
  const editing = editingOverride ?? (Boolean(search.edit) && canEdit)
  const others = (all.data?.items ?? []).filter((each) => each.id !== id)
  const items = doc.items ?? []
  const children = doc.children ?? []
  const startEditing = () => {
    setDraftTitle(null)
    setDraftBody(null)
    setEditingOverride(true)
  }

  return (
    <div className='mx-auto w-full max-w-[68.75rem] px-4 py-4 sm:px-6'>
      <nav
        aria-label='Breadcrumb'
        className='flex flex-wrap items-center gap-1 text-sm text-muted-foreground'
      >
        <Link
          to='/p/$key/documents'
          params={{ key }}
          className='hover:text-foreground hover:underline'
        >
          Documents
        </Link>
        {doc.parent_title && doc.parent_id && (
          <>
            <ChevronRight className='size-3.5' aria-hidden='true' />
            <Link
              to='/p/$key/documents/$id'
              params={{ key, id: String(doc.parent_id) }}
              className='hover:text-foreground hover:underline'
            >
              {doc.parent_title}
            </Link>
          </>
        )}
        <ChevronRight className='size-3.5' aria-hidden='true' />
        <span className='truncate text-foreground'>{doc.title}</span>
      </nav>

      {doc.superseded_by_id && (
        <p className='mt-3 rounded-md border px-3 py-2 text-sm text-muted-foreground'>
          Superseded by{' '}
          <Link
            to='/p/$key/documents/$id'
            params={{ key, id: String(doc.superseded_by_id) }}
            className='font-medium text-foreground hover:underline'
          >
            {doc.superseded_by_title}
          </Link>
          .
        </p>
      )}

      <div className='mt-3 grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_18rem]'>
        <article className='min-w-0'>
          {editing ? (
            <Input
              aria-label='Title'
              className='h-11 text-xl font-semibold md:h-11'
              value={draftTitle ?? doc.title}
              onChange={(event) => setDraftTitle(event.target.value)}
            />
          ) : (
            <h1 className='flex items-center gap-2 text-2xl font-semibold tracking-tight'>
              <span aria-hidden='true'>
                {doc.icon ?? (
                  <FileText className='size-6 text-muted-foreground' />
                )}
              </span>
              <span className='min-w-0 truncate'>{doc.title}</span>
            </h1>
          )}
          <div className='mt-2 flex flex-wrap items-center gap-2 text-sm text-muted-foreground'>
            <KindBadge kind={doc.kind} />
            <StatusBadge status={doc.status} />
            <span>
              {doc.author_name} · updated {timeAgo(doc.updated_at)} · version{' '}
              {doc.version}
            </span>
            {canEdit && !editing && (
              <Button
                type='button'
                variant='outline'
                size='sm'
                className='ms-auto h-8'
                onClick={startEditing}
              >
                <Pencil />
                Edit
              </Button>
            )}
          </div>

          {editing ? (
            <div className='mt-4 grid gap-3'>
              <RichTextField
                label='Body'
                placeholder='Write in Markdown. Checklist lines with dates become action items.'
                value={draftBody ?? doc.body}
                onChange={setDraftBody}
                onSubmit={() => void saveDraft()}
                onCancel={() => setEditingOverride(false)}
                members={members.data ?? []}
                firstIds={[]}
              />
              <p className='text-xs text-muted-foreground'>
                Tip: <code>- [ ] Send the summary · due 2026-12-20</code> is an
                action item with a due date. Convert it below and the ticket key
                is written back here. ⌘↵ saves.
              </p>
              <div className='flex gap-2'>
                <Button
                  type='button'
                  disabled={
                    patch.isPending || !(draftTitle ?? doc.title).trim()
                  }
                  onClick={() => void saveDraft()}
                >
                  Save
                </Button>
                <Button
                  type='button'
                  variant='ghost'
                  onClick={() => setEditingOverride(false)}
                >
                  Cancel
                </Button>
              </div>
            </div>
          ) : doc.body.trim() ? (
            <div className='mt-4'>
              <MarkdownView source={doc.body} members={members.data ?? []} />
            </div>
          ) : (
            <p className='mt-4 text-sm text-muted-foreground'>
              Nothing written yet.
            </p>
          )}

          <section aria-labelledby='doc-items' className='mt-8 grid gap-2'>
            <h2 id='doc-items' className='text-sm font-semibold'>
              Action items
            </h2>
            {items.length === 0 ? (
              <p className='text-sm text-muted-foreground'>
                No checklist lines yet. Add{' '}
                <code>- [ ] Follow up · due 2026-12-20</code> to the body and it
                shows here with its date.
              </p>
            ) : (
              <ul className='grid divide-y rounded-md border'>
                {items.map((item) => (
                  <DocumentItemRow
                    key={item.id}
                    projectKey={key}
                    item={item}
                    canConvert={canEdit}
                    converting={convert.isPending}
                    onConvert={() => convert.mutate(item.id)}
                  />
                ))}
              </ul>
            )}
          </section>

          {children.length > 0 && (
            <section aria-labelledby='doc-children' className='mt-8 grid gap-2'>
              <h2 id='doc-children' className='text-sm font-semibold'>
                Sub-documents
              </h2>
              <ul className='grid divide-y rounded-md border'>
                {children.map((child) => (
                  <li key={child.id}>
                    <Link
                      to='/p/$key/documents/$id'
                      params={{ key, id: String(child.id) }}
                      className='flex items-center gap-2 px-3 py-2.5 text-sm hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none'
                    >
                      <span aria-hidden='true'>
                        {child.icon ?? (
                          <FileText className='size-4 text-muted-foreground' />
                        )}
                      </span>
                      <span className='min-w-0 flex-1 truncate font-medium'>
                        {child.title}
                      </span>
                      <KindBadge kind={child.kind} />
                      <StatusBadge status={child.status} />
                    </Link>
                  </li>
                ))}
              </ul>
            </section>
          )}

          <section aria-labelledby='doc-revisions' className='mt-8 grid gap-2'>
            <h2
              id='doc-revisions'
              className='flex items-center gap-2 text-sm font-semibold'
            >
              <History
                className='size-4 text-muted-foreground'
                aria-hidden='true'
              />
              Version history
            </h2>
            {(revisions.data?.length ?? 0) === 0 ? (
              <p className='text-sm text-muted-foreground'>
                No earlier versions. Saving a new title, status or body keeps
                the one it replaces.
              </p>
            ) : (
              <ul className='grid divide-y rounded-md border'>
                {revisions.data!.map((saved) => (
                  <li
                    key={saved.id}
                    className='flex flex-wrap items-center gap-2 px-3 py-2'
                  >
                    <span className='min-w-0 flex-1 truncate text-sm'>
                      {saved.title}
                    </span>
                    <span className='text-xs text-muted-foreground'>
                      {saved.editor_name} · {timeAgo(saved.created_at)}
                    </span>
                    <Button
                      type='button'
                      variant='ghost'
                      size='sm'
                      className='h-7 px-2 text-xs'
                      aria-pressed={viewingRevision === saved.id}
                      onClick={() =>
                        setViewingRevision(
                          viewingRevision === saved.id ? null : saved.id
                        )
                      }
                    >
                      View
                    </Button>
                    {canEdit && (
                      <Button
                        type='button'
                        variant='ghost'
                        size='sm'
                        className='h-7 px-2 text-xs'
                        disabled={restore.isPending}
                        onClick={() => restore.mutate(saved.id)}
                      >
                        Restore
                      </Button>
                    )}
                  </li>
                ))}
              </ul>
            )}
            {viewingRevision !== null &&
              (revision.data ? (
                <div
                  className='rounded-md border p-3'
                  aria-label='Saved version'
                >
                  <MarkdownView
                    source={revision.data.body}
                    members={members.data ?? []}
                  />
                </div>
              ) : (
                <Skeleton className='h-24' />
              ))}
          </section>
        </article>

        <aside
          className='grid gap-4 rounded-md border p-3'
          aria-label='Document properties'
        >
          <Property label='Kind'>
            <NativeSelect
              aria-label='Kind'
              value={doc.kind}
              disabled={!canEdit}
              onChange={(event) =>
                patch.mutate({ kind: event.target.value as DocumentKind })
              }
            >
              {KINDS.map((each) => (
                <option key={each} value={each}>
                  {each}
                </option>
              ))}
            </NativeSelect>
          </Property>
          <Property label='Status'>
            <NativeSelect
              aria-label='Status'
              value={doc.status}
              disabled={!canEdit}
              onChange={(event) =>
                patch.mutate({ status: event.target.value as DocumentStatus })
              }
            >
              {STATUSES.map((each) => (
                <option key={each} value={each}>
                  {each}
                </option>
              ))}
            </NativeSelect>
          </Property>
          <Property label='Date'>
            <Input
              type='date'
              aria-label='Date'
              value={doc.date ?? ''}
              disabled={!canEdit}
              onChange={(event) =>
                patch.mutate({
                  date: event.target.value ? event.target.value : null,
                })
              }
            />
            <span className='text-xs text-muted-foreground'>
              A meeting's date or a plan's target.
            </span>
          </Property>
          <Property label='Icon (emoji)'>
            <Input
              aria-label='Icon'
              placeholder='📋'
              value={iconDraft ?? doc.icon ?? ''}
              disabled={!canEdit}
              onChange={(event) => setIconDraft(event.target.value)}
              onBlur={() => {
                if (iconDraft !== null && iconDraft !== (doc.icon ?? '')) {
                  patch.mutate({
                    icon: iconDraft.trim() ? iconDraft.trim() : null,
                  })
                }
                setIconDraft(null)
              }}
            />
          </Property>
          <Property label='Labels'>
            <Input
              aria-label='Labels'
              placeholder='payments, launch'
              value={labelsDraft ?? doc.labels.join(', ')}
              disabled={!canEdit}
              onChange={(event) => setLabelsDraft(event.target.value)}
              onBlur={() => {
                if (labelsDraft !== null) {
                  patch.mutate({
                    labels: labelsDraft.split(/[,\s]+/).filter(Boolean),
                  })
                }
                setLabelsDraft(null)
              }}
            />
          </Property>
          <Property label='Linked issue'>
            <Input
              aria-label='Linked issue'
              placeholder={`${key}-12`}
              value={issueDraft ?? doc.issue_key ?? ''}
              disabled={!canEdit}
              onChange={(event) => setIssueDraft(event.target.value)}
              onBlur={() => {
                if (issueDraft === null) return
                const value = issueDraft.trim()
                if (value !== (doc.issue_key ?? '')) {
                  patch.mutate({ issue: value ? value : null })
                }
                setIssueDraft(null)
              }}
            />
            {doc.issue_summary && (
              <span className='truncate text-xs text-muted-foreground'>
                {doc.issue_summary}
              </span>
            )}
          </Property>
          <Property label='Sprint'>
            <NativeSelect
              aria-label='Sprint'
              value={doc.sprint_id ?? ''}
              disabled={!canEdit || sprints.isPending}
              onChange={(event) =>
                patch.mutate({
                  sprint_id: event.target.value
                    ? Number(event.target.value)
                    : null,
                })
              }
            >
              <option value=''>No sprint</option>
              {(sprints.data ?? []).map((sprint) => (
                <option key={sprint.id} value={sprint.id}>
                  {sprint.name}
                </option>
              ))}
            </NativeSelect>
          </Property>
          <Property label='Parent document'>
            <NativeSelect
              aria-label='Parent document'
              value={doc.parent_id ?? ''}
              disabled={!canEdit}
              onChange={(event) =>
                patch.mutate({
                  parent_id: event.target.value
                    ? Number(event.target.value)
                    : null,
                })
              }
            >
              <option value=''>Top level</option>
              {others.map((each) => (
                <option key={each.id} value={each.id}>
                  {each.title}
                </option>
              ))}
            </NativeSelect>
          </Property>
          <Property label='Supersedes'>
            <NativeSelect
              aria-label='Supersedes'
              value={doc.supersedes_id ?? ''}
              disabled={!canEdit}
              onChange={(event) =>
                patch.mutate({
                  supersedes_id: event.target.value
                    ? Number(event.target.value)
                    : null,
                })
              }
            >
              <option value=''>Nothing</option>
              {others.map((each) => (
                <option key={each.id} value={each.id}>
                  {each.title}
                </option>
              ))}
            </NativeSelect>
          </Property>
          <Button
            type='button'
            variant={doc.pinned ? 'secondary' : 'outline'}
            size='sm'
            className='justify-start'
            disabled={!canEdit}
            aria-pressed={doc.pinned}
            onClick={() => patch.mutate({ pinned: !doc.pinned })}
          >
            <Pin className={cn('size-4', doc.pinned && 'fill-current')} />
            {doc.pinned ? 'Pinned in context' : 'Pin in context'}
          </Button>
          {doc.updated_by_name && (
            <p className='text-xs text-muted-foreground'>
              Last saved by {doc.updated_by_name}
            </p>
          )}
          {canEdit &&
            (confirmDelete ? (
              <div className='flex gap-2'>
                <Button
                  type='button'
                  variant='destructive'
                  size='sm'
                  disabled={remove.isPending}
                  onClick={() => remove.mutate()}
                >
                  Confirm delete
                </Button>
                <Button
                  type='button'
                  variant='ghost'
                  size='sm'
                  onClick={() => setConfirmDelete(false)}
                >
                  Keep
                </Button>
              </div>
            ) : (
              <Button
                type='button'
                variant='ghost'
                size='sm'
                className='justify-start text-destructive hover:text-destructive'
                onClick={() => setConfirmDelete(true)}
              >
                <Trash2 className='size-4' />
                Delete document
              </Button>
            ))}
        </aside>
      </div>
    </div>
  )
}
