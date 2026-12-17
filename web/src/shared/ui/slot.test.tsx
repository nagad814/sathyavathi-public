import { createRef, useState } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { render } from 'vitest-browser-react'
import { Slot } from './slot'

describe('Slot', () => {
  it('puts its attributes onto its child and keeps both classes', async () => {
    const screen = await render(
      <Slot id='name' className='a' data-slot='form-control' aria-invalid>
        <input className='b' placeholder='Name' />
      </Slot>
    )

    const field = screen.getByPlaceholder('Name')
    await expect.element(field).toHaveAttribute('id', 'name')
    await expect.element(field).toHaveAttribute('data-slot', 'form-control')
    await expect.element(field).toHaveAttribute('aria-invalid', 'true')
    await expect.element(field).toHaveClass('a')
    await expect.element(field).toHaveClass('b')
    expect(
      screen.container.querySelector('input')?.parentElement?.tagName
    ).toBe('DIV')
  })

  it('runs the child handler first and its own after it', async () => {
    const calls: string[] = []
    const screen = await render(
      <Slot onClick={() => calls.push('slot')}>
        <button onClick={() => calls.push('child')}>Go</button>
      </Slot>
    )

    await screen.getByRole('button', { name: 'Go' }).click()

    expect(calls).toEqual(['child', 'slot'])
  })

  it("skips its own handler when the child prevents the event, and hands the child's state through", async () => {
    const own = vi.fn()
    function Controlled() {
      const [count, setCount] = useState(0)
      return (
        <Slot onClick={own}>
          <button
            onClick={(event) => {
              event.preventDefault()
              setCount(count + 1)
            }}
          >
            Pressed {count} times
          </button>
        </Slot>
      )
    }
    const screen = await render(<Controlled />)

    await screen.getByRole('button', { name: /Pressed/ }).click()

    await expect
      .element(screen.getByRole('button', { name: 'Pressed 1 times' }))
      .toBeVisible()
    expect(own).not.toHaveBeenCalled()
  })

  it('gives its ref and the child ref the same element', async () => {
    const ours = createRef<HTMLButtonElement>()
    const theirs = createRef<HTMLButtonElement>()
    const screen = await render(
      <Slot ref={ours}>
        <button ref={theirs}>Ref</button>
      </Slot>
    )

    const button = screen.getByRole('button', { name: 'Ref' }).element()

    expect(ours.current).toBe(button)
    expect(theirs.current).toBe(button)
  })

  it('leaves a child that is not an element as it is', async () => {
    const screen = await render(
      <div>
        <Slot id='unused'>{null}</Slot>
      </div>
    )

    expect(screen.container.querySelector('#unused')).toBeNull()
  })
})
