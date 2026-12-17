import * as React from 'react'
import * as RadioPrimitive from '@ui-sdk/react/radio'
import { CircleIcon } from 'lucide-react'
import { cn } from '@/shared/lib/utils'

function RadioGroup({
  className,
  ...props
}: React.ComponentProps<typeof RadioPrimitive.RadioGroup>) {
  return (
    <RadioPrimitive.RadioGroup
      data-slot='radio-group'
      className={cn('grid gap-3', className)}
      {...props}
    />
  )
}

function RadioGroupItem({
  className,
  ...props
}: React.ComponentProps<typeof RadioPrimitive.Radio>) {
  return (
    <RadioPrimitive.Radio
      data-slot='radio-group-item'
      className={cn(
        'aspect-square size-4 shrink-0 rounded-full border border-input text-primary shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:bg-input/30 dark:aria-invalid:ring-destructive/40',
        className
      )}
      {...props}
    >
      <RadioPrimitive.RadioIndicator
        data-slot='radio-group-indicator'
        className='relative flex items-center justify-center'
      >
        <CircleIcon className='absolute top-1/2 left-1/2 size-2 -translate-x-1/2 -translate-y-1/2 fill-primary' />
      </RadioPrimitive.RadioIndicator>
    </RadioPrimitive.Radio>
  )
}

export { RadioGroup, RadioGroupItem }
