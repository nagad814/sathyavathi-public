import { Link, useNavigate } from '@tanstack/react-router'
import { Maximize2 } from 'lucide-react'
import { issueNumber } from '@/entities/issue/board-query'
import { issueLinks, useShortcuts } from '@/shared/lib/shortcuts'
import { Button } from '@/shared/ui/button'
import { Dialog, DialogContent, DialogTitle } from '@/shared/ui/dialog'
import { IssueDetail } from './issue-detail'

type IssueDialogProps = {
  projectKey: string
  number: number
  onClose: () => void
}

/** IA §6: the issue over the board, max 960px; a full-screen sheet on a phone (IA §10). */
export const IssueDialog = ({
  projectKey,
  number,
  onClose,
}: IssueDialogProps) => {
  const navigate = useNavigate()
  const issueKey = `${projectKey}-${number}`
  const cardOf = (key?: string) =>
    issueLinks().find((link) => link.dataset.issueKey === key)

  // UI-26: j/k step through the cards or rows under the dialog, replacing the entry so Esc still goes back to the view.
  useShortcuts((event) => {
    const step = event.key === 'j' ? 1 : event.key === 'k' ? -1 : 0
    if (!step) return
    const keys = issueLinks().map((link) => link.dataset.issueKey)
    const at = keys.indexOf(issueKey)
    const next = at < 0 ? undefined : keys[at + step]
    if (!next) return
    event.preventDefault()
    const to = issueNumber(next)
    void navigate({
      to: '.',
      search: (prev) => ({ ...prev, issue: to }),
      mask: {
        to: '/p/$key/issues/$number',
        params: { key: projectKey, number: String(to) },
      },
      replace: true,
    })
  })

  return (
    <Dialog
      open
      onOpenChange={(open, details) => {
        // A field that handles Escape itself (`data-own-escape`) keeps the dialog open.
        const target = details.event?.target
        if (
          !open &&
          details.reason === 'escape-key' &&
          target instanceof Element &&
          target.closest('[data-own-escape]')
        )
          return
        if (!open) onClose()
      }}
    >
      <DialogContent
        aria-describedby={undefined}
        data-issue-dialog
        // The selection follows the last issue shown, not the card that opened the dialog.
        finalFocus={() => cardOf(issueKey) ?? undefined}
        className='max-h-[calc(100svh-4rem)] overflow-y-auto max-md:m-0 max-md:h-dvh max-md:max-h-none max-md:w-screen max-md:max-w-none max-md:rounded-none max-md:border-0 max-md:p-4 sm:max-w-[960px] xl:max-w-[1080px]'
      >
        <DialogTitle className='sr-only'>{issueKey}</DialogTitle>
        <p role='status' className='sr-only'>
          {issueKey}
        </p>
        <div className='pe-8'>
          <IssueDetail
            projectKey={projectKey}
            number={number}
            onDeleted={onClose}
            actions={
              <Button
                variant='ghost'
                className='h-11 md:h-8'
                render={
                  <Link
                    to='/p/$key/issues/$number'
                    params={{ key: projectKey, number: String(number) }}
                  />
                }
              >
                <Maximize2 />
                Open as page
              </Button>
            }
          />
        </div>
      </DialogContent>
    </Dialog>
  )
}
