import { useState, type FormEvent } from 'react'
import {
  SegmentedControl,
  SegmentedControlItem,
} from '@ui-sdk/react/segmented-control'
import { Loader2 } from 'lucide-react'
import type {
  CreateMemory,
  Memory,
  MemoryKind,
  MemoryScope,
  SupersedeMemory,
  UpdateMemory,
} from '@/shared/api/client'
import { useT } from '@/shared/i18n/i18n'
import { cn } from '@/shared/lib/utils'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/shared/ui/alert-dialog'
import { Button } from '@/shared/ui/button'
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/shared/ui/dialog'
import { Input } from '@/shared/ui/input'
import { Label } from '@/shared/ui/label'
import { Switch } from '@/shared/ui/switch'
import { Textarea } from '@/shared/ui/textarea'
import type { MemoryActions } from './memory-row'
import {
  useCreateMemory,
  useForgetMemory,
  useRetireMemory,
  useSupersedeMemory,
  useUpdateMemory,
} from './memory-write'
import { messages } from './messages'

const KINDS: MemoryKind[] = ['decision', 'preference', 'procedure', 'fact']
const KIND_KEY = {
  decision: 'decision',
  preference: 'preference',
  procedure: 'procedure',
  fact: 'fact',
} as const

type Draft = {
  mode: 'create' | 'edit' | 'supersede'
  memory?: Memory
  issue: string
}

const SegmentedOption = ({
  value,
  selected,
  children,
}: {
  value: string
  selected: boolean
  children: string
}) => (
  <SegmentedControlItem
    value={value}
    className={cn(
      'flex h-11 cursor-pointer items-center justify-center rounded-md px-1 text-sm font-medium text-muted-foreground md:h-9',
      selected &&
        'bg-background text-foreground shadow-xs dark:bg-primary-fill dark:text-primary-fill-foreground'
    )}
  >
    {children}
  </SegmentedControlItem>
)

/**
 * The add/edit/replace dialog and the retire/delete confirmations for one project, with the
 * menu actions that open them. One owner per surface (panel or issue page) keeps the rows in
 * `memory-row.tsx` dumb.
 */
export const useMemoryDialogs = (
  projectKey: string
): {
  dialogs: React.ReactNode
  actions: MemoryActions
  create: (issueKey?: string) => void
} => {
  const t = useT(messages)
  const [draft, setDraft] = useState<Draft | null>(null)
  const [confirm, setConfirm] = useState<{
    action: 'retire' | 'forget'
    memory: Memory
  } | null>(null)
  const close = () => setDraft(null)
  const create = useCreateMemory(projectKey, close)
  const update = useUpdateMemory(projectKey, close)
  const supersede = useSupersedeMemory(projectKey, close)
  const retire = useRetireMemory(projectKey, () => setConfirm(null))
  const forget = useForgetMemory(projectKey, () => setConfirm(null))
  const togglePin = useUpdateMemory(projectKey)

  const [text, setText] = useState('')
  const [kind, setKind] = useState<MemoryKind>('fact')
  const [scope, setScope] = useState<MemoryScope>('project')
  const [pinned, setPinned] = useState(false)
  const [issue, setIssue] = useState('')

  const open = (next: Draft) => {
    setText(next.memory?.text ?? '')
    setKind(next.memory?.kind ?? 'fact')
    setScope(next.memory?.scope ?? 'project')
    setPinned(next.memory?.pinned ?? false)
    setIssue(next.memory?.issue_key ?? next.issue)
    setDraft(next)
  }

  const submit = (event: FormEvent) => {
    event.preventDefault()
    if (!draft) return
    const clean = text.trim()
    if (!clean || clean.length > 2000) return
    const issueKey = issue.trim()
    if (draft.mode === 'create') {
      const input: CreateMemory = {
        text: clean,
        kind,
        scope,
        pinned,
        ...(issueKey ? { issue: issueKey } : {}),
      }
      create.mutate(input)
    } else if (draft.mode === 'edit' && draft.memory) {
      const input: UpdateMemory = {
        text: clean,
        kind,
        scope,
        pinned,
        issue: issueKey || null,
      }
      update.mutate({ id: draft.memory.id, change: input })
    } else if (draft.mode === 'supersede' && draft.memory) {
      const input: SupersedeMemory = {
        text: clean,
        kind,
        scope,
        pinned,
        ...(issueKey ? { issue: issueKey } : {}),
      }
      supersede.mutate({ id: draft.memory.id, input })
    }
  }

  const pending = create.isPending || update.isPending || supersede.isPending
  const title =
    draft?.mode === 'edit'
      ? t('editMemory')
      : draft?.mode === 'supersede'
        ? t('supersedeTitle')
        : t('addMemory')
  const submitLabel =
    draft?.mode === 'supersede'
      ? t('replaceMemory')
      : draft?.mode === 'edit'
        ? t('saveChanges')
        : t('addMemory')

  const actions: MemoryActions = {
    onTogglePin: (memory) =>
      togglePin.mutate({
        id: memory.id,
        change: { pinned: !memory.pinned },
      }),
    onEdit: (memory) => open({ mode: 'edit', memory, issue: '' }),
    onSupersede: (memory) => open({ mode: 'supersede', memory, issue: '' }),
    onRetire: (memory) => setConfirm({ action: 'retire', memory }),
    onForget: (memory) => setConfirm({ action: 'forget', memory }),
  }

  const dialogs = (
    <>
      <Dialog
        open={draft !== null}
        onOpenChange={(nextOpen) => !nextOpen && close()}
      >
        <DialogContent className='max-w-lg'>
          <form onSubmit={submit} className='grid gap-4'>
            <DialogHeader>
              <DialogTitle>{title}</DialogTitle>
            </DialogHeader>
            {draft?.mode === 'supersede' && draft.memory && (
              <div className='grid gap-1 rounded-md border bg-muted/50 p-3'>
                <span className='text-xs font-medium text-muted-foreground'>
                  {t('supersedeOld')}
                </span>
                <p className='text-sm text-muted-foreground line-through'>
                  {draft.memory.text}
                </p>
              </div>
            )}
            <div className='grid gap-1.5'>
              <Label htmlFor='memory-text'>{t('memoryText')}</Label>
              <Textarea
                id='memory-text'
                value={text}
                onChange={(event) => setText(event.target.value)}
                rows={4}
                maxLength={2000}
                autoFocus
              />
              <p className='text-xs text-muted-foreground'>
                {t('charCount', { count: text.length })}
              </p>
            </div>
            <div className='grid gap-1.5'>
              <span id='memory-kind-label' className='text-sm font-medium'>
                {t('kind')}
              </span>
              <SegmentedControl
                value={kind}
                onValueChange={(value) => value && setKind(value as MemoryKind)}
                aria-labelledby='memory-kind-label'
                className='grid grid-cols-4 gap-1 rounded-lg border bg-muted p-1'
              >
                {KINDS.map((each) => (
                  <SegmentedOption
                    key={each}
                    value={each}
                    selected={each === kind}
                  >
                    {t(KIND_KEY[each])}
                  </SegmentedOption>
                ))}
              </SegmentedControl>
            </div>
            <div className='grid gap-1.5'>
              <span id='memory-scope-label' className='text-sm font-medium'>
                {t('scope')}
              </span>
              <SegmentedControl
                value={scope}
                onValueChange={(value) =>
                  value && setScope(value as MemoryScope)
                }
                aria-labelledby='memory-scope-label'
                className='grid grid-cols-2 gap-1 rounded-lg border bg-muted p-1'
              >
                <SegmentedOption value='project' selected={scope === 'project'}>
                  {t('scopeProjectOption')}
                </SegmentedOption>
                <SegmentedOption value='private' selected={scope === 'private'}>
                  {t('scopePrivateOption')}
                </SegmentedOption>
              </SegmentedControl>
            </div>
            <div className='grid gap-1.5'>
              <Label htmlFor='memory-issue'>{t('issueLabel')}</Label>
              <Input
                id='memory-issue'
                value={issue}
                onChange={(event) => setIssue(event.target.value)}
                placeholder={t('issuePlaceholder')}
              />
            </div>
            <div className='flex items-center justify-between gap-3'>
              <Label htmlFor='memory-pin'>{t('pinFirst')}</Label>
              <Switch
                id='memory-pin'
                checked={pinned}
                onCheckedChange={setPinned}
                aria-label={t('pinFirst')}
              />
            </div>
            <DialogFooter>
              <Button
                type='button'
                variant='outline'
                onClick={close}
                disabled={pending}
              >
                {t('cancel')}
              </Button>
              <Button type='submit' disabled={pending || !text.trim()}>
                {pending && <Loader2 className='animate-spin' />}
                {submitLabel}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      <AlertDialog
        open={confirm !== null}
        onOpenChange={(nextOpen) => !nextOpen && setConfirm(null)}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {confirm?.action === 'forget'
                ? t('forgetTitle')
                : t('retireTitle')}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {confirm?.action === 'forget'
                ? t('forgetDescription')
                : t('retireDescription')}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('cancel')}</AlertDialogCancel>
            <AlertDialogAction
              disabled={retire.isPending || forget.isPending}
              onClick={() => {
                if (!confirm) return
                if (confirm.action === 'forget')
                  forget.mutate(confirm.memory.id)
                else retire.mutate(confirm.memory.id)
              }}
            >
              {confirm?.action === 'forget'
                ? t('confirmForget')
                : t('confirmRetire')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )

  return {
    dialogs,
    actions,
    create: (issueKey = '') => open({ mode: 'create', issue: issueKey }),
  }
}
