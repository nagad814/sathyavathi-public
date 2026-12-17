import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { FileText } from 'lucide-react'
import {
  KindBadge,
  StatusBadge,
  TicketChip,
} from '@/features/document/document-shared'
import {
  documentItemsQuery,
  documentsQuery,
} from '@/entities/document/document-queries'
import { LoadFailed } from '@/shared/ui/load-failed'
import { Skeleton } from '@/shared/ui/skeleton'

/** D70/D71 on the issue itself: the documents about this issue and the meeting action items
 * that became tickets here, each with the ticket's live status. */
export const IssueDocuments = ({
  projectKey,
  number,
}: {
  projectKey: string
  number: number
}) => {
  const about = useQuery(
    documentsQuery(projectKey, { issue: number, limit: 50 })
  )
  const items = useQuery(documentItemsQuery(projectKey, {}))
  const linkedItems = (items.data ?? []).filter(
    (item) =>
      item.issue_id !== null &&
      Number(item.issue_key?.split('-').at(-1)) === number
  )
  const pending = about.isPending || items.isPending
  const failed = about.isError || items.isError
  const docs = about.data?.items ?? []
  if (!pending && !failed && docs.length === 0 && linkedItems.length === 0)
    return null
  return (
    <section aria-labelledby='issue-documents' className='grid gap-2'>
      <h3 id='issue-documents' className='text-sm font-semibold'>
        Documents
      </h3>
      {pending ? (
        <div
          role='status'
          aria-label='Loading documents'
          className='grid gap-2'
        >
          <Skeleton className='h-12' />
        </div>
      ) : failed ? (
        <LoadFailed
          message="Couldn't load documents."
          onRetry={() => {
            void about.refetch()
            void items.refetch()
          }}
        />
      ) : (
        <>
          {docs.length > 0 && (
            <ul className='grid divide-y rounded-md border'>
              {docs.map((doc) => (
                <li key={doc.id}>
                  <Link
                    to='/p/$key/documents/$id'
                    params={{ key: projectKey, id: String(doc.id) }}
                    className='flex flex-wrap items-center gap-2 px-3 py-2 hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none'
                  >
                    <span aria-hidden='true'>
                      {doc.icon ?? (
                        <FileText className='size-4 text-muted-foreground' />
                      )}
                    </span>
                    <span className='min-w-0 flex-1 truncate text-sm font-medium'>
                      {doc.title}
                    </span>
                    <KindBadge kind={doc.kind} />
                    <StatusBadge status={doc.status} />
                  </Link>
                </li>
              ))}
            </ul>
          )}
          {linkedItems.length > 0 && (
            <ul className='grid divide-y rounded-md border'>
              {linkedItems.map((item) => (
                <li
                  key={item.id}
                  className='flex flex-wrap items-center gap-2 px-3 py-2 text-sm'
                >
                  <span className='min-w-0 flex-1 truncate'>{item.title}</span>
                  <Link
                    to='/p/$key/documents/$id'
                    params={{ key: projectKey, id: String(item.document_id) }}
                    className='text-muted-foreground hover:text-foreground hover:underline'
                  >
                    {item.document_title}
                  </Link>
                  <TicketChip projectKey={projectKey} item={item} />
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  )
}
