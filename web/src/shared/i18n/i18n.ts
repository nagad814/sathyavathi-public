import { Fragment, type ReactNode, createElement, useMemo } from 'react'

type Plural = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string }
type Message = string | Plural
export type Messages = Record<string, Message>
type Params = Record<string, string | number>

/** The copy of one slice: a string per key, or `{ one, other }` where a count is read aloud. */
export const defineMessages = <const M extends Messages>(en: M) => en

const pluralRules = new Intl.PluralRules('en')
const numbers = new Intl.NumberFormat('en')

type Translator<M extends Messages> = {
  (key: keyof M & string, params?: Params): string
  rich: (key: keyof M & string, nodes: Record<string, ReactNode>) => ReactNode[]
}

const translator = <M extends Messages>(messages: M): Translator<M> => {
  const t = (key: keyof M & string, params: Params = {}) => {
    const message = messages[key]
    const text =
      typeof message === 'string'
        ? message
        : (message[pluralRules.select(Number(params.count))] ?? message.other)
    return text.replace(/\{(\w+)\}/g, (placeholder, name: string) => {
      const value = params[name]
      if (value === undefined) return placeholder
      return typeof value === 'number' ? numbers.format(value) : value
    })
  }
  const rich = (key: keyof M & string, nodes: Record<string, ReactNode>) =>
    t(key)
      .split(/(\{\w+\})/)
      .map((part, index) =>
        createElement(
          Fragment,
          { key: index },
          index % 2 ? (nodes[part.slice(1, -1)] ?? part) : part
        )
      )
  return Object.assign(t, { rich })
}

/**
 * `t(key, params)` and `t.rich(key, nodes)` read the English copy of `messages` (D62). The app
 * speaks English alone (D65), so there is nothing to load and nothing to switch.
 */
export const useT = <M extends Messages>(messages: M) =>
  useMemo(() => translator(messages), [messages])
