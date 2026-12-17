import { type ReactNode, useState } from 'react'
import { useInfiniteQuery, useQuery } from '@tanstack/react-query'
import { X } from 'lucide-react'
import { NotificationRow } from '@/features/read-notifications/notification-row'
import { useMarkAllRead } from '@/features/read-notifications/read-notifications'
import {
  notificationsQuery,
  unreadCountQuery,
} from '@/entities/notification/notification-queries'
import { useT } from '@/shared/i18n/i18n'
import { useIsMobile } from '@/shared/lib/use-mobile'
import { Button } from '@/shared/ui/button'
import { LoadFailed } from '@/shared/ui/load-failed'
import { Popover, PopoverContent, PopoverTrigger } from '@/shared/ui/popover'
import {
  Sheet,
  SheetContent,
  SheetTitle,
  SheetTrigger,
} from '@/shared/ui/sheet'
import { Skeleton } from '@/shared/ui/skeleton'
import { NotificationsButton } from './notifications-button'
import { messages } from './notifications-menu/messages'

const TITLE_ID = 'notifications-title'
const TALL = 'h-11 md:h-9'

const NotificationList = ({ onNavigate }: { onNavigate: () => void }) => {
  const t = useT(messages)
  const list = useInfiniteQuery(notificationsQuery())
  if (!list.data)
    return list.isError ? (
      <LoadFailed
        message={t('notificationsFailed')}
        action={t('tryAgain')}
        onRetry={() => void list.refetch()}
      />
    ) : (
      <div
        role='status'
        aria-label={t('loadingNotifications')}
        className='grid'
      >
        {[0, 1, 2].map((row) => (
          <Skeleton key={row} className='my-px h-20' />
        ))}
      </div>
    )
  if (list.data.length === 0)
    return (
      <p className='px-2 py-8 text-center text-sm text-muted-foreground'>
        {t('caughtUp')}
      </p>
    )
  return (
    <>
      <ul className='grid'>
        {list.data.map((each) => (
          <NotificationRow
            key={each.id}
            notification={each}
            onNavigate={onNavigate}
          />
        ))}
      </ul>
      {list.hasNextPage && (
        <Button
          variant='ghost'
          className={`w-full ${TALL}`}
          disabled={list.isFetchingNextPage}
          onClick={() => void list.fetchNextPage()}
        >
          {t('loadMore')}
        </Button>
      )}
    </>
  )
}

const Panel = ({
  title,
  close,
  onNavigate,
}: {
  title: ReactNode
  close?: ReactNode
  onNavigate: () => void
}) => {
  const t = useT(messages)
  const { data } = useQuery(unreadCountQuery)
  const markAll = useMarkAllRead()
  return (
    <>
      <div className='flex items-center gap-1 border-b py-1 ps-4 pe-1'>
        <div className='flex-1 text-base font-semibold'>{title}</div>
        {data?.count ? (
          <Button
            variant='ghost'
            className={TALL}
            onClick={() => markAll.mutate()}
          >
            {t('markAllRead')}
          </Button>
        ) : null}
        {close}
      </div>
      <div className='min-h-0 flex-1 overflow-y-auto p-2'>
        <NotificationList onNavigate={onNavigate} />
      </div>
    </>
  )
}

/** SAN-172 Q7: a popover from the bell; a sheet from the bottom on phones. */
export const NotificationsMenu = () => {
  const [open, setOpen] = useState(false)
  const t = useT(messages)
  const narrow = useIsMobile()
  const close = () => setOpen(false)

  if (narrow)
    return (
      <Sheet side='bottom' open={open} onOpenChange={setOpen}>
        <SheetTrigger render={<NotificationsButton />} />
        <SheetContent className='max-h-[85dvh] gap-0 rounded-t-xl bg-popover p-0 text-popover-foreground [&>button]:hidden'>
          <Panel
            title={
              <SheetTitle className='flex-1 text-base font-semibold'>
                {t('notifications')}
              </SheetTitle>
            }
            close={
              <Button variant='ghost' className='size-11 p-0' onClick={close}>
                <X className='size-4' aria-hidden />
                <span className='sr-only'>{t('close')}</span>
              </Button>
            }
            onNavigate={close}
          />
        </SheetContent>
      </Sheet>
    )

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger render={<NotificationsButton />} />
      <PopoverContent
        aria-labelledby={TITLE_ID}
        align='end'
        className='flex max-h-[min(36rem,calc(100dvh-5rem))] w-96 flex-col p-0'
      >
        <Panel
          title={<h2 id={TITLE_ID}>{t('notifications')}</h2>}
          onNavigate={close}
        />
      </PopoverContent>
    </Popover>
  )
}
