import { createFileRoute } from '@tanstack/react-router'
import { DocumentsPage } from '@/pages/documents/documents-page'
import { documentsQuery } from '@/entities/document/document-queries'

export const Route = createFileRoute('/_authenticated/p/$key/documents/')({
  loader: async ({ context: { queryClient }, params }) => {
    void queryClient.prefetchQuery(documentsQuery(params.key, { limit: 50 }))
  },
  component: DocumentsPage,
})
