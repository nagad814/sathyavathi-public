import { useRef, useState } from 'react'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import {
  SegmentedControl,
  SegmentedControlItem,
} from '@ui-sdk/react/segmented-control'
import { sessionQuery } from '@/entities/session/session-query'
import { api, dataOrThrow } from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { type Theme, applyTheme } from '@/shared/lib/theme'
import { cn } from '@/shared/lib/utils'
import { messages } from './messages'

const THEMES = ['light', 'dark', 'system'] satisfies Theme[]

/** SAN-93: applies the choice at once, saves it to the account, and puts the last saved one back if the save fails. */
export const ThemeControl = ({ saved }: { saved: Theme }) => {
  const t = useT(messages)
  const queryClient = useQueryClient()
  const [choice, setChoice] = useState(saved)
  const lastSaved = useRef(saved)
  const picked = useRef(saved)
  const save = useMutation({
    scope: { id: 'me' },
    mutationFn: async (theme: Theme) =>
      dataOrThrow(await api.PATCH('/api/me', { body: { theme } })),
    onSuccess: (user) => {
      lastSaved.current = user.theme
      queryClient.setQueryData(sessionQuery.queryKey, user)
    },
    onError: (_, theme) => {
      if (theme !== picked.current) return
      picked.current = lastSaved.current
      setChoice(lastSaved.current)
      applyTheme(lastSaved.current)
    },
  })

  const choose = (theme: Theme) => {
    picked.current = theme
    setChoice(theme)
    applyTheme(theme)
    save.mutate(theme)
  }

  return (
    <div className='grid gap-1.5'>
      <span id='theme-label' className='text-sm font-medium'>
        {t('theme')}
      </span>
      <SegmentedControl
        value={choice}
        onValueChange={(value) => choose(value as Theme)}
        aria-labelledby='theme-label'
        aria-describedby='theme-status'
        className='grid grid-cols-3 gap-1 rounded-lg border bg-muted p-1'
      >
        {THEMES.map((theme) => (
          <SegmentedControlItem
            key={theme}
            value={theme}
            className='flex h-11 cursor-pointer items-center justify-center rounded-md text-sm font-medium text-muted-foreground data-checked:bg-background data-checked:text-foreground data-checked:shadow-xs md:h-9 dark:data-checked:bg-primary-fill dark:data-checked:text-primary-fill-foreground'
          >
            {t(theme)}
          </SegmentedControlItem>
        ))}
      </SegmentedControl>
      <p
        id='theme-status'
        role='status'
        className={cn(
          'min-h-5 text-sm',
          save.isError ? 'text-destructive' : 'text-muted-foreground'
        )}
      >
        {save.isError && t('themeFailed')}
        {save.isSuccess && t('saved')}
      </p>
    </div>
  )
}
