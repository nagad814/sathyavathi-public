import { Link } from '@tanstack/react-router'
import { ArrowRight, CalendarDays, CheckSquare, Square } from 'lucide-react'
import { KIND_LABELS, STATUS_LABELS } from '@/entities/document/document-labels'
import type {
  DocumentItem,
  DocumentKind,
  DocumentStatus,
} from '@/shared/api/client'
import { cn } from '@/shared/lib/utils'
import { Badge } from '@/shared/ui/badge'
import { Button } from '@/shared/ui/button'

const STATUS_TONES: Record<DocumentStatus, string> = {
  draft: 'bg-muted text-muted-foreground',
  proposed: 'bg-amber-100 text-amber-900 dark:bg-amber-950 dark:text-amber-200',
  accepted:
    'bg-emerald-100 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200',
  deprecated:
    'bg-orange-100 text-orange-900 dark:bg-orange-950 dark:text-orange-200',
  superseded: 'bg-muted text-muted-foreground line-through',
  archived: 'bg-muted text-muted-foreground',
}

export const KindBadge = ({ kind }: { kind: DocumentKind }) => (
  <Badge variant='outline' className='shrink-0'>
    {KIND_LABELS[kind]}
  </Badge>
)

export const StatusBadge = ({ status }: { status: DocumentStatus }) => (
  <span
    className={cn(
      'inline-flex shrink-0 items-center rounded-full px-2 py-0.5 text-xs font-medium',
      STATUS_TONES[status]
    )}
  >
    {STATUS_LABELS[status]}
  </span>
)

/** The due date of an action item; past and open reads urgent (D71). */
export const DueChip = ({ item }: { item: DocumentItem }) => {
  if (!item.due_date) return null
  const overdue =
    !item.done &&
    !item.issue_done &&
    item.due_date < new Date().toISOString().slice(0, 10)
  return (
    <span
      className={cn(
        'inline-flex shrink-0 items-center gap-1 text-xs',
        overdue ? 'font-medium text-destructive' : 'text-muted-foreground'
      )}
    >
      <CalendarDays className='size-3.5' aria-hidden='true' />
      {item.due_date}
      {overdue && ' · overdue'}
    </span>
  )
}

/** The ticket an action item became, linking to the issue with its live status (D71). */
export const TicketChip = ({
  projectKey,
  item,
}: {
  projectKey: string
  item: DocumentItem
}) => {
  if (!item.issue_key) return null
  const number = Number(item.issue_key.split('-').at(-1))
  return (
    <Link
      to='/p/$key/issues/$number'
      params={{ key: projectKey, number: String(number) }}
      className='inline-flex shrink-0 items-center gap-1 rounded-full bg-accent px-2 py-0.5 text-xs font-medium text-accent-foreground hover:underline'
      title={item.issue_summary ?? undefined}
    >
      {item.issue_key}
      {item.issue_status_name && (
        <span className='font-normal'>· {item.issue_status_name}</span>
      )}
    </Link>
  )
}

/** One action item: its checkbox state, due date, linked ticket or convert action (D71). */
export const DocumentItemRow = ({
  projectKey,
  item,
  canConvert,
  converting,
  onConvert,
  showDocument,
}: {
  projectKey: string
  item: DocumentItem
  canConvert: boolean
  converting: boolean
  onConvert: () => void
  showDocument?: boolean
}) => {
  const done = item.done || item.issue_done
  return (
    <li className='flex flex-wrap items-center gap-x-2 gap-y-1 px-3 py-2'>
      {done ? (
        <CheckSquare
          className='size-4 shrink-0 text-emerald-600'
          aria-label='Done'
        />
      ) : (
        <Square
          className='size-4 shrink-0 text-muted-foreground'
          aria-label='Open'
        />
      )}
      <span
        className={cn(
          'min-w-0 flex-1 truncate text-sm',
          done && 'text-muted-foreground line-through'
        )}
      >
        {item.title}
      </span>
      <DueChip item={item} />
      <TicketChip projectKey={projectKey} item={item} />
      {!item.issue_key && canConvert && (
        <Button
          type='button'
          variant='ghost'
          size='sm'
          className='h-7 shrink-0 px-2 text-xs'
          disabled={converting}
          onClick={onConvert}
        >
          Convert to ticket
          <ArrowRight className='size-3.5' aria-hidden='true' />
        </Button>
      )}
      {showDocument && (
        <span className='w-full truncate text-xs text-muted-foreground'>
          {item.document_title}
        </span>
      )}
    </li>
  )
}
