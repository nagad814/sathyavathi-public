import * as React from 'react'
import * as PopoverPrimitive from '@ui-sdk/react/popover'
import { cn } from '@/shared/lib/utils'

function Popover({
  ...props
}: React.ComponentProps<typeof PopoverPrimitive.Popover>) {
  return <PopoverPrimitive.Popover data-slot='popover' {...props} />
}

function PopoverTrigger({
  ...props
}: React.ComponentProps<typeof PopoverPrimitive.PopoverTrigger>) {
  return (
    <PopoverPrimitive.PopoverTrigger data-slot='popover-trigger' {...props} />
  )
}

function PopoverContent({
  className,
  align = 'center',
  sideOffset = 4,
  ...props
}: React.ComponentProps<typeof PopoverPrimitive.PopoverContent>) {
  return (
    <PopoverPrimitive.PopoverContent
      data-slot='popover-content'
      align={align}
      sideOffset={sideOffset}
      // A dialog's scroll lock cancels wheel and touch moves from portals outside its content; keep them here.
      onWheel={(event) => event.stopPropagation()}
      onTouchMove={(event) => event.stopPropagation()}
      className={cn(
        'z-50 w-72 origin-(--transform-origin) animate-in rounded-md border bg-popover p-4 text-popover-foreground shadow-md outline-hidden duration-150 ease-out fade-in-0 zoom-in-95 data-ending-style:animate-out data-ending-style:fade-out-0 data-ending-style:zoom-out-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2',
        className
      )}
      {...props}
    />
  )
}

export { Popover, PopoverTrigger, PopoverContent }
