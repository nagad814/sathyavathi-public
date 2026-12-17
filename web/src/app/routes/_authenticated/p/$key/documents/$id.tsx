import { createFileRoute } from '@tanstack/react-router'
import { DocumentPage } from '@/pages/documents/document-page'
import { documentQuery } from '@/entities/document/document-queries'

export const Route = createFileRoute('/_authenticated/p/$key/documents/$id')({
  validateSearch: (search: Record<string, unknown>): { edit?: boolean } => ({
    edit: search.edit === true || search.edit === 'true' ? true : undefined,
  }),
  loader: async ({ context: { queryClient }, params }) => {
    void queryClient.prefetchQuery(documentQuery(params.key, Number(params.id)))
  },
  component: DocumentPage,
})
