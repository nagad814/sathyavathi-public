import * as React from 'react'
import { cn } from '@/shared/lib/utils'

type Event = { defaultPrevented: boolean }

/** The child's handler runs first; a prevented event stops before the slot's own. */
const both =
  (ours: unknown, theirs: unknown) =>
  (...args: unknown[]) => {
    const event = args[0] as Event
    if (typeof theirs === 'function') theirs(...args)
    if (!event?.defaultPrevented && typeof ours === 'function') ours(...args)
  }

const set = (ref: unknown, node: unknown) => {
  if (typeof ref === 'function') ref(node)
  else if (ref && typeof ref === 'object')
    (ref as React.MutableRefObject<unknown>).current = node
}

const bothRefs = (ours: unknown, theirs: unknown) => (node: unknown) => {
  set(theirs, node)
  set(ours, node)
}

type SlotProps = React.HTMLAttributes<HTMLElement> &
  React.RefAttributes<HTMLElement> & { children?: React.ReactNode }

/** Puts its props onto its single child element, as the SDK's `render` does for a part. */
export const Slot = ({ children, ...props }: SlotProps) => {
  if (!React.isValidElement<Record<string, unknown>>(children))
    return <>{children}</>
  const merged: Record<string, unknown> = { ...props }
  for (const [key, value] of Object.entries(children.props)) {
    if (key === 'className')
      merged.className = cn(props.className, value as string)
    else if (key === 'style')
      merged.style = { ...props.style, ...(value as object) }
    else if (key === 'ref') merged.ref = bothRefs(props.ref, value)
    else if (typeof value === 'function' && typeof merged[key] === 'function')
      merged[key] = both(merged[key], value)
    else merged[key] = value
  }
  return React.cloneElement(children, merged)
}
