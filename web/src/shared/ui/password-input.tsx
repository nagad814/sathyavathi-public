import * as React from 'react'
import { Eye, EyeOff } from 'lucide-react'
import { useT } from '@/shared/i18n/i18n'
import { cn } from '@/shared/lib/utils'
import { Button } from './button'
import { Input } from './input'
import { messages } from './messages'

type PasswordInputProps = Omit<
  React.InputHTMLAttributes<HTMLInputElement>,
  'type' | 'value' | 'defaultValue'
> & {
  value?: string
  defaultValue?: string
  ref?: React.Ref<HTMLInputElement>
}

export function PasswordInput({
  className,
  disabled,
  ref,
  ...props
}: PasswordInputProps) {
  const t = useT(messages)
  const [showPassword, setShowPassword] = React.useState(false)

  return (
    <div className={cn('relative rounded-md', className)}>
      <Input
        type={showPassword ? 'text' : 'password'}
        className='h-11 pe-11 md:h-9'
        ref={ref}
        disabled={disabled}
        {...props}
      />
      <Button
        type='button'
        size='icon'
        variant='ghost'
        disabled={disabled}
        className='absolute inset-e-0 top-1/2 size-11 -translate-y-1/2 rounded-md text-muted-foreground'
        onClick={() => setShowPassword((prev) => !prev)}
      >
        {showPassword ? <Eye size={18} /> : <EyeOff size={18} />}
        <span className='sr-only'>
          {showPassword ? t('hidePassword') : t('showPassword')}
        </span>
      </Button>
    </div>
  )
}
