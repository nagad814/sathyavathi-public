import { useQuery } from '@tanstack/react-query'
import { Plus } from 'lucide-react'
import { MemoryRow } from '@/features/memory/memory-row'
import { messages } from '@/features/memory/messages'
import { useMemoryDialogs } from '@/features/memory/use-memory-dialogs'
import { contextQuery, memoriesQuery } from '@/entities/memory/memory-queries'
import { projectQuery } from '@/entities/project/project-queries'
import { sessionQuery } from '@/entities/session/session-query'
import type { Memory } from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { Button } from '@/shared/ui/button'
import { Disclosure } from '@/shared/ui/disclosure'
import { LoadFailed } from '@/shared/ui/load-failed'
import { Skeleton } from '@/shared/ui/skeleton'

/** D64 in the open on the issue itself: what the project remembers about this issue (and,
 * under a disclosure, about the issues it links to), with the same actions as the panel. */
export const IssueMemories = ({
  projectKey,
  number,
}: {
  projectKey: string
  number: number
}) => {
  const t = useT(messages)
  const me = useQuery(sessionQuery).data
  const role = useQuery(projectQuery(projectKey)).data?.role ?? 'member'
  const { dialogs, actions, create } = useMemoryDialogs(projectKey)
  const about = useQuery(
    memoriesQuery(projectKey, { issue: number, state: 'current', limit: 50 })
  )
  const context = useQuery(
    contextQuery(projectKey, { issue: number, limit: 50 })
  )
  const linked = (context.data?.memories ?? []).filter(
    (entry) => entry.reason === 'linked'
  )

  const canEdit = (authorId: number) => me?.id === authorId || role === 'admin'
  const rows = (items: Memory[]) =>
    items.map((memory) => (
      <MemoryRow
        key={memory.id}
        memory={memory}
        projectKey={projectKey}
        canEdit={canEdit(memory.author_id)}
        actions={actions}
      />
    ))

  return (
    <section aria-labelledby='issue-memories' className='grid gap-2'>
      <div className='flex items-center gap-2'>
        <h3 id='issue-memories' className='flex-1 text-sm font-semibold'>
          {t('aboutIssueTitle')}
        </h3>
        <Button
          type='button'
          variant='outline'
          size='sm'
          className='h-11 md:h-8'
          onClick={() => create(`${projectKey}-${number}`)}
        >
          <Plus />
          {t('addMemory')}
        </Button>
      </div>
      {about.isPending ? (
        <div
          role='status'
          aria-label={t('loadingMemories')}
          className='grid gap-2'
        >
          <Skeleton className='h-14' />
        </div>
      ) : about.isError ? (
        <LoadFailed
          message={t('memoriesFailed')}
          action={t('tryAgain')}
          onRetry={() => void about.refetch()}
        />
      ) : (about.data?.items.length ?? 0) === 0 ? (
        <p className='text-sm text-muted-foreground'>{t('noMemories')}</p>
      ) : (
        <ul className='grid divide-y rounded-md border'>
          {rows(about.data.items)}
        </ul>
      )}
      {linked.length > 0 && (
        <Disclosure title={t('aboutLinkedTitle')}>
          <ul className='mb-2 grid divide-y rounded-md border'>
            {rows(linked)}
          </ul>
        </Disclosure>
      )}
      {dialogs}
    </section>
  )
}
