import { Link } from '@tanstack/react-router'
import {
  Archive,
  Ellipsis,
  Lock,
  Pencil,
  Pin,
  PinOff,
  Replace,
  Trash2,
} from 'lucide-react'
import { timeAgo } from '@/entities/issue/time-ago'
import type { Memory } from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { Button } from '@/shared/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/shared/ui/dropdown-menu'
import { messages } from './messages'

export type MemoryActions = {
  onTogglePin: (memory: Memory) => void
  onEdit: (memory: Memory) => void
  onSupersede: (memory: Memory) => void
  onRetire: (memory: Memory) => void
  onForget: (memory: Memory) => void
}

const KIND_KEY = {
  decision: 'decision',
  preference: 'preference',
  procedure: 'procedure',
  fact: 'fact',
} as const

/**
 * One memory as a person or an agent left it (D64): the statement, what kind it is, who
 * wrote it and when, and — for the author or an admin — the things one can do to it.
 */
export const MemoryRow = ({
  memory,
  projectKey,
  isNew,
  canEdit,
  actions,
}: {
  memory: Memory
  projectKey: string
  isNew?: boolean
  canEdit?: boolean
  actions?: MemoryActions
}) => {
  const t = useT(messages)
  const edited =
    memory.updated_at !== memory.created_at ? timeAgo(memory.updated_at) : null
  const issueNumber = memory.issue_key?.split('-').pop()
  return (
    <li className='grid gap-1.5 px-3 py-2.5'>
      <p className='text-sm wrap-break-word'>{memory.text}</p>
      <div className='flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground'>
        <span className='rounded-full border px-1.5 py-0.5 font-medium text-foreground'>
          {t(KIND_KEY[memory.kind])}
        </span>
        {memory.pinned && (
          <span className='inline-flex items-center gap-1'>
            <Pin className='size-3' aria-hidden='true' />
            {t('pinned')}
          </span>
        )}
        {memory.retired_at && (
          <span className='rounded-full border px-1.5 py-0.5 font-medium'>
            {t('retiredBadge')}
          </span>
        )}
        {memory.scope === 'private' && (
          <span className='inline-flex items-center gap-1'>
            <Lock className='size-3' aria-hidden='true' />
            {t('scopeOnlyMe')}
          </span>
        )}
        {isNew && (
          <span className='rounded-full bg-primary px-1.5 py-0.5 font-medium text-primary-foreground'>
            {t('newBadge')}
          </span>
        )}
        {memory.issue_key && issueNumber && (
          <Link
            to='/p/$key/issues/$number'
            params={{ key: projectKey, number: issueNumber }}
            className='font-medium text-primary hover:underline'
          >
            {memory.issue_key}
          </Link>
        )}
        <span>
          {memory.author_name} · {timeAgo(memory.created_at)}
          {edited && <> · {t('editedAgo', { ago: edited })}</>}
        </span>
        {canEdit && actions && (
          <DropdownMenu>
            <DropdownMenuTrigger
              render={
                <Button
                  variant='ghost'
                  size='icon'
                  className='ms-auto size-8 md:size-7'
                  aria-label={t('edit')}
                >
                  <Ellipsis />
                </Button>
              }
            />
            <DropdownMenuContent align='end'>
              {!memory.retired_at && (
                <DropdownMenuItem onSelect={() => actions.onTogglePin(memory)}>
                  {memory.pinned ? <PinOff /> : <Pin />}
                  {memory.pinned ? t('unpin') : t('pin')}
                </DropdownMenuItem>
              )}
              <DropdownMenuItem onSelect={() => actions.onEdit(memory)}>
                <Pencil />
                {t('edit')}
              </DropdownMenuItem>
              {!memory.retired_at && (
                <DropdownMenuItem onSelect={() => actions.onSupersede(memory)}>
                  <Replace />
                  {t('supersede')}
                </DropdownMenuItem>
              )}
              <DropdownMenuSeparator />
              {!memory.retired_at && (
                <DropdownMenuItem onSelect={() => actions.onRetire(memory)}>
                  <Archive />
                  {t('retire')}
                </DropdownMenuItem>
              )}
              <DropdownMenuItem
                variant='destructive'
                onSelect={() => actions.onForget(memory)}
              >
                <Trash2 />
                {t('forget')}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
    </li>
  )
}
