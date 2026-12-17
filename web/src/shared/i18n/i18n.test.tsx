import { describe, expect, it } from 'vitest'
import { render, renderHook } from 'vitest-browser-react'
import { defineMessages, useT } from './i18n'

const messages = defineMessages({
  hello: 'Hello, {name}',
  total: 'Total {count}',
  issues: { one: '{count} issue', other: '{count} issues' },
  sentence: 'Send {header} first',
})

const translate = async () => (await renderHook(() => useT(messages))).result

describe('i18n', () => {
  it('fills params and formats numbers in English', async () => {
    const t = await translate()

    expect(t.current('hello', { name: 'Ada' })).toBe('Hello, Ada')
    expect(t.current('hello')).toBe('Hello, {name}')
    expect(t.current('total', { count: 1234 })).toBe('Total 1,234')
  })

  it('picks the plural form from the count', async () => {
    const t = await translate()

    expect(t.current('issues', { count: 1 })).toBe('1 issue')
    expect(t.current('issues', { count: 0 })).toBe('0 issues')
    expect(t.current('issues', { count: 2 })).toBe('2 issues')
  })

  it('puts nodes inside a sentence', async () => {
    const t = await translate()
    const screen = await render(
      <p>{t.current.rich('sentence', { header: <code>X-Key</code> })}</p>
    )

    await expect
      .element(screen.getByRole('paragraph'))
      .toHaveTextContent('Send X-Key first')
    await expect
      .element(screen.getByText('X-Key'))
      .toHaveProperty('tagName', 'CODE')
  })
})
