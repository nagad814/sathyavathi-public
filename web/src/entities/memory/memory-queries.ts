import { queryOptions } from '@tanstack/react-query'
import { api, dataOrThrow, type MemoryFilter } from '@/shared/api/client'

export const MEMORIES_KEY = ['memories']

export type MemoryListFilter = MemoryFilter & { limit?: number }

/** A project's memories (D64), newest first; with `q`, by meaning when the server has a
 * provider, else by word. One page is enough for the panel (50 at most with `q`). */
export const memoriesQuery = (
  projectKey: string,
  filter: MemoryListFilter = {}
) =>
  queryOptions({
    queryKey: [...MEMORIES_KEY, projectKey, filter],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/memories', {
          params: {
            path: { key: projectKey },
            query: { ...filter, cursor: undefined },
          },
        })
      ),
  })

export type ContextParams = { issue?: number; q?: string; limit?: number }

/** What an agent reads first (D64/D69): pinned, about the issue, about linked issues, then
 * matches or the newest — each memory once, with its reason. */
export const contextQuery = (projectKey: string, params: ContextParams = {}) =>
  queryOptions({
    queryKey: [...MEMORIES_KEY, projectKey, 'context', params],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/context', {
          params: { path: { key: projectKey }, query: params },
        })
      ),
  })

const seenKey = (projectKey: string) => `sathyavathi:context-seen:${projectKey}`

/** When the user last had the context panel open, per project (0 = never). */
export const readSeen = (projectKey: string): number => {
  try {
    return Number(localStorage.getItem(seenKey(projectKey))) || 0
  } catch {
    return 0
  }
}

export const writeSeen = (projectKey: string, at: number) => {
  try {
    localStorage.setItem(seenKey(projectKey), String(at))
  } catch {
    // Private mode and friends: the badge simply never clears.
  }
}
