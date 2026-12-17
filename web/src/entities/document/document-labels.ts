import type { DocumentKind, DocumentStatus } from '@/shared/api/client'

export const KIND_LABELS: Record<DocumentKind, string> = {
  plan: 'Plan',
  adr: 'ADR',
  meeting: 'Meeting',
  document: 'Document',
}

export const STATUS_LABELS: Record<DocumentStatus, string> = {
  draft: 'Draft',
  proposed: 'Proposed',
  accepted: 'Accepted',
  deprecated: 'Deprecated',
  superseded: 'Superseded',
  archived: 'Archived',
}
