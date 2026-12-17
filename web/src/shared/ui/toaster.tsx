import { useEffect } from 'react'
import {
  toast as sdkToast,
  Toast,
  ToastAction,
  ToastClose,
  ToastDescription,
  ToastRegion,
  ToastTitle,
} from '@ui-sdk/react/toast'
import { X } from 'lucide-react'
import { toasterMounted } from '@/shared/lib/toast'
import { cn } from '@/shared/lib/utils'

export function Toaster({ className }: { className?: string }) {
  useEffect(() => {
    toasterMounted()
    // A remount would show toasts left over from the previous mount.
    return () => sdkToast.dismiss()
  }, [])
  return (
    <ToastRegion
      side='bottom'
      align='end'
      aria-label='Notifications'
      className={cn(
        'pointer-events-none fixed z-[100] flex flex-col gap-2 outline-none',
        className
      )}
    >
      {() => (
        <Toast className='pointer-events-auto flex w-[min(24rem,calc(100vw-2rem))] items-start gap-2 rounded-md border bg-popover p-3 text-popover-foreground shadow-lg data-type-error:border-destructive/50'>
          <div className='grid min-w-0 flex-1 gap-0.5'>
            <ToastTitle className='text-sm font-medium' />
            <ToastDescription className='text-sm text-muted-foreground empty:hidden' />
          </div>
          <ToastAction className='h-11 shrink-0 rounded-md px-2 text-sm font-medium text-primary hover:bg-accent md:h-8' />
          <ToastClose
            aria-label='Dismiss'
            className='size-11 shrink-0 translate-x-1 -translate-y-1.5 rounded-md text-muted-foreground hover:bg-accent md:size-8'
          >
            <X className='size-4' aria-hidden='true' />
          </ToastClose>
        </Toast>
      )}
    </ToastRegion>
  )
}
