import type { ReactNode } from 'react'
import {
  Collapsible,
  CollapsiblePanel,
  CollapsibleTrigger,
} from '@ui-sdk/react/collapsible'
import { ChevronDown } from 'lucide-react'

/** A collapsible box with a chevron that turns when it opens. */
export const Disclosure = ({
  title,
  children,
}: {
  title: ReactNode
  children: ReactNode
}) => (
  <Collapsible className='group rounded-md border px-3'>
    <CollapsibleTrigger className='flex min-h-11 w-full cursor-pointer items-center gap-2 text-left text-sm font-medium'>
      <ChevronDown
        aria-hidden='true'
        className='size-4 shrink-0 -rotate-90 text-muted-foreground transition-transform duration-150 ease-out group-data-open:rotate-0'
      />
      {title}
    </CollapsibleTrigger>
    <CollapsiblePanel keepMounted>{children}</CollapsiblePanel>
  </Collapsible>
)
