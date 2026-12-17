import { useMemo, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import {
  SegmentedControl,
  SegmentedControlItem,
} from '@ui-sdk/react/segmented-control'
import { Sparkles } from 'lucide-react'
import {
  contextQuery,
  memoriesQuery,
  type MemoryListFilter,
} from '@/entities/memory/memory-queries'
import { sessionQuery } from '@/entities/session/session-query'
import type { ContextReason, Memory, MemoryKind } from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { useIsMobile } from '@/shared/lib/use-mobile'
import { cn } from '@/shared/lib/utils'
import { Button } from '@/shared/ui/button'
import { Disclosure } from '@/shared/ui/disclosure'
import { Input } from '@/shared/ui/input'
import { Label } from '@/shared/ui/label'
import { LoadFailed } from '@/shared/ui/load-failed'
import {
  Sheet,
  SheetContent,
  SheetHeader,
  SheetTitle,
  SheetDescription,
} from '@/shared/ui/sheet'
import { Skeleton } from '@/shared/ui/skeleton'
import { Switch } from '@/shared/ui/switch'
import { MemoryRow } from './memory-row'
import { useDreamMemories } from './memory-write'
import { messages } from './messages'
import { useMemoryDialogs } from './use-memory-dialogs'

const KINDS: MemoryKind[] = ['decision', 'preference', 'procedure', 'fact']
const KIND_KEY = {
  decision: 'decision',
  preference: 'preference',
  procedure: 'procedure',
  fact: 'fact',
} as const

const REASON_ORDER: ContextReason[] = [
  'pinned',
  'issue',
  'linked',
  'match',
  'recent',
]
const REASON_KEY = {
  pinned: 'reasonPinned',
  issue: 'reasonIssue',
  linked: 'reasonLinked',
  match: 'reasonMatch',
  recent: 'reasonRecent',
} as const

type ScopeChoice = 'all' | 'project' | 'private'

const dayStart = (time: number) => {
  const date = new Date(time)
  date.setHours(0, 0, 0, 0)
  return date.getTime()
}

const Group = ({
  title,
  children,
}: {
  title: string
  children: React.ReactNode
}) => (
  <section className='grid gap-0.5 py-2'>
    <h3 className='px-3 pb-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase'>
      {title}
    </h3>
    <ul className='grid divide-y'>{children}</ul>
  </section>
)

/**
 * D64/D69 in the open: everything the project remembers, newest and pinned first, plus the
 * exact set an agent would read (`GET …/context`) grouped by why each memory is in it.
 */
export const ContextPanel = ({
  projectKey,
  role,
  seenAt,
  open,
  onOpenChange,
}: {
  projectKey: string
  role: 'admin' | 'member'
  seenAt: number
  open: boolean
  onOpenChange: (open: boolean) => void
}) => {
  const t = useT(messages)
  const narrow = useIsMobile()
  const me = useQuery(sessionQuery).data
  const [query, setQuery] = useState('')
  const [kind, setKind] = useState<MemoryKind | undefined>(undefined)
  const [scope, setScope] = useState<ScopeChoice>('all')
  const [showRetired, setShowRetired] = useState(false)
  const { dialogs, actions, create } = useMemoryDialogs(projectKey)
  const dream = useDreamMemories(projectKey)

  const filter: MemoryListFilter = {
    ...(query.trim() ? { q: query.trim() } : {}),
    ...(kind ? { kind } : {}),
    ...(scope !== 'all' ? { scope } : {}),
    state: showRetired ? 'all' : 'current',
    limit: query.trim() ? 50 : 20,
  }
  const recent = useQuery(memoriesQuery(projectKey, filter))
  const context = useQuery(
    contextQuery(projectKey, {
      ...(query.trim() ? { q: query.trim() } : {}),
      limit: 50,
    })
  )

  const canEdit = (memory: Memory) =>
    me?.id === memory.author_id || role === 'admin'
  const isNew = (memory: Memory) => Date.parse(memory.created_at) > seenAt

  const [now] = useState(() => Date.now())
  const groups = useMemo(() => {
    const items = recent.data?.items ?? []
    if (query.trim()) return [{ title: t('matches'), items }]
    const todayStart = dayStart(now)
    const yesterdayStart = todayStart - 86_400_000
    const pinned = items.filter((memory) => memory.pinned)
    const rest = items.filter((memory) => !memory.pinned)
    const laid: { title: string; items: Memory[] }[] = []
    if (pinned.length > 0) laid.push({ title: t('pinned'), items: pinned })
    const buckets: [string, Memory[]][] = [
      [t('today'), rest.filter((m) => Date.parse(m.created_at) >= todayStart)],
      [
        t('yesterday'),
        rest.filter((m) => {
          const at = Date.parse(m.created_at)
          return at >= yesterdayStart && at < todayStart
        }),
      ],
      [
        t('earlier'),
        rest.filter((m) => Date.parse(m.created_at) < yesterdayStart),
      ],
    ]
    for (const [title, bucket] of buckets) {
      if (bucket.length > 0) laid.push({ title, items: bucket })
    }
    return laid
  }, [recent.data, query, t, now])

  const contextGroups = useMemo(() => {
    const items = context.data?.memories ?? []
    return REASON_ORDER.map((reason) => ({
      reason,
      items: items.filter((entry) => entry.reason === reason),
    })).filter((group) => group.items.length > 0)
  }, [context.data])

  const contextChars = (context.data?.memories ?? []).reduce(
    (sum, entry) => sum + entry.text.length,
    0
  )

  const row = (memory: Memory) => (
    <MemoryRow
      key={memory.id}
      memory={memory}
      projectKey={projectKey}
      isNew={isNew(memory)}
      canEdit={canEdit(memory)}
      actions={actions}
    />
  )

  return (
    <Sheet
      side={narrow ? 'bottom' : 'right'}
      open={open}
      onOpenChange={onOpenChange}
    >
      <SheetContent
        className={cn(
          'flex flex-col gap-0 bg-popover p-0 text-popover-foreground',
          narrow ? 'max-h-[85dvh] rounded-t-xl' : 'w-full sm:max-w-md'
        )}
      >
        <SheetHeader className='border-b p-4 pb-3'>
          <SheetTitle>{t('contextTitle')}</SheetTitle>
          <SheetDescription>{t('contextSubtitle')}</SheetDescription>
        </SheetHeader>
        <div className='grid gap-2.5 border-b p-4'>
          <div className='flex items-center gap-2'>
            <Input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder={t('searchPlaceholder')}
              aria-label={t('searchPlaceholder')}
              className='min-w-0 flex-1'
            />
            {role === 'admin' && (
              <Button
                type='button'
                variant='outline'
                className='h-11 shrink-0 md:h-9'
                disabled={dream.isPending}
                onClick={() =>
                  dream.mutate((embedded, retired) =>
                    t('dreamed', { embedded, retired })
                  )
                }
              >
                <Sparkles />
                {t('dream')}
              </Button>
            )}
          </div>
          <div
            className='flex flex-wrap items-center gap-1.5'
            role='group'
            aria-label={t('kind')}
          >
            <Button
              type='button'
              size='sm'
              variant={kind === undefined ? 'default' : 'outline'}
              aria-pressed={kind === undefined}
              onClick={() => setKind(undefined)}
            >
              {t('allKinds')}
            </Button>
            {KINDS.map((each) => (
              <Button
                key={each}
                type='button'
                size='sm'
                variant={kind === each ? 'default' : 'outline'}
                aria-pressed={kind === each}
                onClick={() => setKind(each)}
              >
                {t(KIND_KEY[each])}
              </Button>
            ))}
          </div>
          <div className='flex flex-wrap items-center gap-3'>
            <SegmentedControl
              value={scope}
              onValueChange={(value) => value && setScope(value as ScopeChoice)}
              aria-label={t('scope')}
              className='grid flex-1 grid-cols-3 gap-1 rounded-lg border bg-muted p-1 sm:flex-none'
            >
              {(
                [
                  ['all', t('scopeAll')],
                  ['project', t('scopeProject')],
                  ['private', t('scopeMine')],
                ] as [ScopeChoice, string][]
              ).map(([value, label]) => (
                <SegmentedControlItem
                  key={value}
                  value={value}
                  className={cn(
                    'flex h-11 cursor-pointer items-center justify-center rounded-md px-2 text-sm font-medium text-muted-foreground md:h-9',
                    scope === value &&
                      'bg-background text-foreground shadow-xs dark:bg-primary-fill dark:text-primary-fill-foreground'
                  )}
                >
                  {label}
                </SegmentedControlItem>
              ))}
            </SegmentedControl>
            <span className='ms-auto flex items-center gap-2'>
              <Switch
                id='context-show-retired'
                checked={showRetired}
                onCheckedChange={setShowRetired}
                aria-label={t('showRetired')}
              />
              <Label
                htmlFor='context-show-retired'
                className='text-sm font-normal'
              >
                {t('showRetired')}
              </Label>
            </span>
          </div>
        </div>
        <div className='min-h-0 flex-1 overflow-y-auto'>
          {recent.isPending ? (
            <div
              role='status'
              aria-label={t('loadingMemories')}
              className='grid gap-2 p-4'
            >
              {[0, 1, 2].map((rowIndex) => (
                <Skeleton key={rowIndex} className='h-16' />
              ))}
            </div>
          ) : recent.isError ? (
            <div className='p-4'>
              <LoadFailed
                message={t('memoriesFailed')}
                action={t('tryAgain')}
                onRetry={() => void recent.refetch()}
              />
            </div>
          ) : (recent.data?.items.length ?? 0) === 0 ? (
            <div className='grid gap-2 p-6 text-center'>
              <p className='font-medium'>
                {query.trim() ? t('noMatches') : t('noMemories')}
              </p>
              {!query.trim() && (
                <p className='text-sm text-muted-foreground'>
                  {t('noMemoriesHint')}
                </p>
              )}
            </div>
          ) : (
            groups.map((group) => (
              <Group key={group.title} title={group.title}>
                {group.items.map(row)}
              </Group>
            ))
          )}
          {context.data && context.data.memories.length > 0 && (
            <div className='border-t px-0 py-1'>
              <Disclosure title={t('agentsSee')}>
                <div className='grid pb-2'>
                  {contextGroups.map((group) => (
                    <Group
                      key={group.reason}
                      title={t(REASON_KEY[group.reason])}
                    >
                      {group.items.map(row)}
                    </Group>
                  ))}
                  <p className='px-3 pt-1 text-xs text-muted-foreground'>
                    {t('contextMeta', {
                      count: context.data.memories.length,
                      chars: contextChars.toLocaleString(),
                    })}
                    {context.data.memories.length >= 50 && (
                      <> · {t('contextCap')}</>
                    )}
                  </p>
                </div>
              </Disclosure>
            </div>
          )}
          {context.data &&
            ((context.data.documents?.length ?? 0) > 0 ||
              (context.data.action_items?.length ?? 0) > 0) && (
              <div className='border-t px-0 py-1'>
                <Disclosure title='Documents and action items agents see'>
                  <div className='grid gap-1 px-3 pb-2'>
                    {(context.data.documents ?? []).map((entry) => (
                      <p key={entry.id} className='truncate text-sm'>
                        <Link
                          to='/p/$key/documents/$id'
                          params={{ key: projectKey, id: String(entry.id) }}
                          className='font-medium hover:underline'
                          onClick={() => onOpenChange(false)}
                        >
                          {entry.title}
                        </Link>{' '}
                        <span className='text-xs text-muted-foreground'>
                          {entry.reason}
                          {entry.excerpt ? ` — ${entry.excerpt}` : ''}
                        </span>
                      </p>
                    ))}
                    {(context.data.action_items ?? []).map((item) => (
                      <p key={item.id} className='truncate text-sm'>
                        ☐ {item.title}
                        {item.due_date && (
                          <span className='text-xs text-muted-foreground'>
                            {' '}
                            · due {item.due_date}
                          </span>
                        )}
                      </p>
                    ))}
                  </div>
                </Disclosure>
              </div>
            )}
        </div>
        <div className='border-t p-3'>
          <Button type='button' className='w-full' onClick={() => create()}>
            {t('addMemory')}
          </Button>
        </div>
        {dialogs}
      </SheetContent>
    </Sheet>
  )
}
