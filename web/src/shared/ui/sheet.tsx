import * as React from 'react'
import * as DrawerPrimitive from '@ui-sdk/react/drawer'
import { XIcon } from 'lucide-react'
import { cn } from '@/shared/lib/utils'

type Side = NonNullable<
  React.ComponentProps<typeof DrawerPrimitive.Drawer>['side']
>

// The drawer takes the side on its root; the content sizes itself by it with plain classes, so a
// call site's `w-full` still wins over the default the way it did.
const SheetSide = React.createContext<Side>('right')

function Sheet({
  side = 'right',
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.Drawer>) {
  return (
    <SheetSide value={side}>
      <DrawerPrimitive.Drawer data-slot='sheet' side={side} {...props} />
    </SheetSide>
  )
}

function SheetTrigger({
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.DrawerTrigger>) {
  return <DrawerPrimitive.DrawerTrigger data-slot='sheet-trigger' {...props} />
}

function SheetClose({
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.DrawerClose>) {
  return <DrawerPrimitive.DrawerClose data-slot='sheet-close' {...props} />
}

function SheetContent({
  className,
  children,
  ...props
}: Omit<
  React.ComponentProps<typeof DrawerPrimitive.DrawerContent>,
  'children'
> & { children?: React.ReactNode }) {
  const side = React.useContext(SheetSide)
  return (
    <>
      <DrawerPrimitive.DrawerBackdrop
        data-slot='sheet-overlay'
        className='bg-black/40'
      />
      <DrawerPrimitive.DrawerContent
        data-slot='sheet-content'
        className={cn(
          'flex flex-col gap-4 bg-background shadow-lg outline-hidden',
          ((side === 'left' || side === 'start') &&
            'h-full w-3/4 border-e sm:max-w-sm') ||
            ((side === 'right' || side === 'end') &&
              'h-full w-3/4 border-s sm:max-w-sm') ||
            (side === 'top' && 'h-auto border-b') ||
            (side === 'bottom' && 'h-auto border-t'),
          className
        )}
        {...props}
      >
        {children}
        <DrawerPrimitive.DrawerClose className='absolute inset-e-4 top-4 rounded-xs opacity-70 ring-offset-background transition-opacity hover:opacity-100 focus:ring-2 focus:ring-ring focus:ring-offset-2 focus:outline-hidden disabled:pointer-events-none data-open:bg-secondary'>
          <XIcon className='size-4' />
          <span className='sr-only'>Close</span>
        </DrawerPrimitive.DrawerClose>
      </DrawerPrimitive.DrawerContent>
    </>
  )
}

function SheetHeader({ className, ...props }: React.ComponentProps<'div'>) {
  return (
    <div
      data-slot='sheet-header'
      className={cn('flex flex-col gap-1.5 p-4', className)}
      {...props}
    />
  )
}

function SheetFooter({ className, ...props }: React.ComponentProps<'div'>) {
  return (
    <div
      data-slot='sheet-footer'
      className={cn('mt-auto flex flex-col gap-2 p-4', className)}
      {...props}
    />
  )
}

function SheetTitle({
  className,
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.DrawerTitle>) {
  return (
    <DrawerPrimitive.DrawerTitle
      data-slot='sheet-title'
      className={cn('font-semibold text-foreground', className)}
      {...props}
    />
  )
}

function SheetDescription({
  className,
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.DrawerDescription>) {
  return (
    <DrawerPrimitive.DrawerDescription
      data-slot='sheet-description'
      className={cn('text-sm text-muted-foreground', className)}
      {...props}
    />
  )
}

export {
  Sheet,
  SheetTrigger,
  SheetClose,
  SheetContent,
  SheetHeader,
  SheetFooter,
  SheetTitle,
  SheetDescription,
}
