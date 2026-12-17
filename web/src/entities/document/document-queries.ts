import { queryOptions } from '@tanstack/react-query'
import { api, dataOrThrow, type DocumentFilter } from '@/shared/api/client'

export const DOCUMENTS_KEY = ['documents']

/** A project's documents (D70), newest first; with `q`, by text (title first). */
export const documentsQuery = (
  projectKey: string,
  filter: DocumentFilter = {}
) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, filter],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/documents', {
          params: { path: { key: projectKey }, query: filter },
        })
      ),
  })

/** One document in full: body, children and action items with their tickets (D70/D71). */
export const documentQuery = (projectKey: string, id: number) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, id],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/documents/{id}', {
          params: { path: { key: projectKey, id } },
        })
      ),
  })

export type ItemListFilter = {
  document_id?: number
  open?: boolean
  overdue?: boolean
}

/** Action items across a project (D71), earliest due first. */
export const documentItemsQuery = (
  projectKey: string,
  filter: ItemListFilter = {}
) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, 'items', filter],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/documents/items', {
          params: { path: { key: projectKey }, query: filter },
        })
      ),
  })

/** A document's saved versions, newest first (D70). */
export const revisionsQuery = (projectKey: string, id: number) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, id, 'revisions'],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/documents/{id}/revisions', {
          params: { path: { key: projectKey, id } },
        })
      ),
  })

/** One saved version in full (D70). */
export const revisionQuery = (
  projectKey: string,
  id: number,
  revisionId: number
) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, id, 'revisions', revisionId],
    queryFn: async () =>
      dataOrThrow(
        await api.GET(
          '/api/projects/{key}/documents/{id}/revisions/{revision_id}',
          {
            params: {
              path: { key: projectKey, id, revision_id: revisionId },
            },
          }
        )
      ),
  })

/** The project's sprints, for a document's sprint link (D70). */
export const documentSprintsQuery = (projectKey: string) =>
  queryOptions({
    queryKey: [...DOCUMENTS_KEY, projectKey, 'sprints'],
    queryFn: async () =>
      dataOrThrow(
        await api.GET('/api/projects/{key}/sprints', {
          params: { path: { key: projectKey } },
        })
      ),
  })
