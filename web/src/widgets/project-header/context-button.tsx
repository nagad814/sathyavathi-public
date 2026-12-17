import { Suspense, lazy, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { BrainCircuit } from 'lucide-react'
import { messages } from '@/features/memory/messages'
import {
  memoriesQuery,
  readSeen,
  writeSeen,
} from '@/entities/memory/memory-queries'
import type { MemberRole } from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { Button } from '@/shared/ui/button'

// Lazy: the panel (and its dialog) are opened rarely; the header badge is the only
// always-mounted cost, and its query is shared with the panel's first page.
const ContextPanel = lazy(() =>
  import('@/features/memory/context-panel').then((module) => ({
    default: module.ContextPanel,
  }))
)

/**
 * The project context entry point (D64/D69): a header button whose badge counts memories
 * added since the panel was last opened. Closing the panel marks everything seen.
 */
export const ContextButton = ({
  projectKey,
  role,
}: {
  projectKey: string
  role: MemberRole
}) => {
  const t = useT(messages)
  const [open, setOpen] = useState(false)
  const [seenAt, setSeenAt] = useState(() => readSeen(projectKey))
  const recent = useQuery(memoriesQuery(projectKey, { limit: 50 }))
  const unseen = (recent.data?.items ?? []).filter(
    (memory) => Date.parse(memory.created_at) > seenAt
  ).length

  const onOpenChange = (next: boolean) => {
    setOpen(next)
    if (!next) {
      const now = Date.now()
      writeSeen(projectKey, now)
      setSeenAt(now)
    }
  }

  return (
    <>
      <Button
        type='button'
        variant='outline'
        className='relative h-11 min-w-11 md:h-9'
        aria-label={t('contextButton')}
        aria-haspopup='dialog'
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <BrainCircuit />
        <span className='max-sm:hidden'>{t('contextButton')}</span>
        {unseen > 0 && !open && (
          <span
            data-testid='context-unseen'
            className='absolute -end-1.5 -top-1.5 flex h-5 min-w-5 items-center justify-center rounded-full bg-primary px-1 text-[11px] font-semibold text-primary-foreground'
          >
            {unseen > 9 ? '9+' : unseen}
          </span>
        )}
      </Button>
      {open && (
        <Suspense fallback={null}>
          <ContextPanel
            projectKey={projectKey}
            role={role}
            seenAt={seenAt}
            open={open}
            onOpenChange={onOpenChange}
          />
        </Suspense>
      )}
    </>
  )
}
