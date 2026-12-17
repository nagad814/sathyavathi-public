import * as React from 'react'
import * as AlertDialogPrimitive from '@ui-sdk/react/alert-dialog'
import { cn } from '@/shared/lib/utils'
import { buttonVariants } from '@/shared/ui/button'

function AlertDialog({
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialog>) {
  return (
    <AlertDialogPrimitive.AlertDialog data-slot='alert-dialog' {...props} />
  )
}

function AlertDialogTrigger({
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogTrigger>) {
  return (
    <AlertDialogPrimitive.AlertDialogTrigger
      data-slot='alert-dialog-trigger'
      {...props}
    />
  )
}

function AlertDialogContent({
  className,
  ...props
}: Omit<
  React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogContent>,
  'children'
> & { children?: React.ReactNode }) {
  return (
    <>
      <AlertDialogPrimitive.AlertDialogBackdrop
        data-slot='alert-dialog-overlay'
        className='bg-black/40'
      />
      <AlertDialogPrimitive.AlertDialogContent
        data-slot='alert-dialog-content'
        className={cn(
          'fixed inset-0 z-50 m-auto grid h-fit w-full max-w-[calc(100%-2rem)] animate-in gap-4 rounded-lg border bg-background p-6 shadow-lg duration-200 ease-out fade-in-0 zoom-in-95 data-ending-style:animate-out data-ending-style:fade-out-0 data-ending-style:zoom-out-95 sm:max-w-lg',
          className
        )}
        {...props}
      />
    </>
  )
}

function AlertDialogHeader({
  className,
  ...props
}: React.ComponentProps<'div'>) {
  return (
    <div
      data-slot='alert-dialog-header'
      className={cn('flex flex-col gap-2 text-start', className)}
      {...props}
    />
  )
}

function AlertDialogFooter({
  className,
  ...props
}: React.ComponentProps<'div'>) {
  return (
    <div
      data-slot='alert-dialog-footer'
      className={cn(
        'flex flex-col-reverse gap-2 sm:flex-row sm:justify-end',
        className
      )}
      {...props}
    />
  )
}

function AlertDialogTitle({
  className,
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogTitle>) {
  return (
    <AlertDialogPrimitive.AlertDialogTitle
      data-slot='alert-dialog-title'
      className={cn('text-lg font-semibold', className)}
      {...props}
    />
  )
}

function AlertDialogDescription({
  className,
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogDescription>) {
  return (
    <AlertDialogPrimitive.AlertDialogDescription
      data-slot='alert-dialog-description'
      className={cn('text-sm text-muted-foreground', className)}
      {...props}
    />
  )
}

function AlertDialogAction({
  className,
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogClose>) {
  return (
    <AlertDialogPrimitive.AlertDialogClose
      value='confirm'
      className={cn(buttonVariants(), className)}
      {...props}
    />
  )
}

function AlertDialogCancel({
  className,
  ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogClose>) {
  return (
    <AlertDialogPrimitive.AlertDialogClose
      className={cn(buttonVariants({ variant: 'outline' }), className)}
      {...props}
    />
  )
}

/** What `finalFocus` and `initialFocus` take: an element, a selector, or a function returning one. */
type FocusTarget = NonNullable<
  React.ComponentProps<typeof AlertDialogContent>['finalFocus']
>

export {
  AlertDialog,
  AlertDialogTrigger,
  AlertDialogContent,
  AlertDialogHeader,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogDescription,
  AlertDialogAction,
  AlertDialogCancel,
  type FocusTarget,
}
