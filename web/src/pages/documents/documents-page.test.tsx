import { beforeEach, describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import type { DocumentItem, DocumentSummary } from '@/shared/api/client'
import { renderApp } from '@/test/render-app'
import { inProjects } from '@/test/stub-api'

const summary = (over: Partial<DocumentSummary> = {}): DocumentSummary => ({
  id: 7,
  kind: 'plan',
  status: 'accepted',
  title: 'Q3 payments plan',
  excerpt: 'Stop losing Fridays.',
  icon: null,
  labels: ['payments'],
  parent_id: null,
  parent_title: null,
  issue_key: 'WEB-1',
  issue_summary: 'Payments fail on Fridays',
  sprint_id: null,
  sprint_name: null,
  supersedes_id: null,
  supersedes_title: null,
  superseded_by_id: null,
  superseded_by_title: null,
  pinned: true,
  date: '2026-12-15',
  author_id: 1,
  author_name: 'Alice',
  updated_by_id: null,
  updated_by_name: null,
  created_at: '2026-12-14T10:00:00Z',
  updated_at: '2026-12-14T10:00:00Z',
  version: 2,
  ...over,
})

const item = (over: Partial<DocumentItem> = {}): DocumentItem => ({
  id: 11,
  document_id: 7,
  document_title: 'Q3 payments plan',
  document_kind: 'plan',
  title: 'Chase the invoice',
  done: false,
  due_date: '2020-01-03',
  issue_id: 12,
  issue_key: 'WEB-12',
  issue_summary: 'Chase the invoice',
  issue_status_name: 'In progress',
  issue_status_category: 'in_progress',
  issue_assignee_name: null,
  issue_done: false,
  position: 0,
  created_at: '2026-12-14T10:00:00Z',
  updated_at: '2026-12-14T10:00:00Z',
  ...over,
})

const LIST = 'GET /api/projects/WEB/documents'
const ITEMS = 'GET /api/projects/WEB/documents/items'

describe('documents page', () => {
  beforeEach(() => page.viewport(1280, 800))

  it('lists plans and ADRs with their links, then the open action items', async () => {
    inProjects({
      [LIST]: {
        status: 200,
        body: {
          items: [
            summary(),
            summary({
              id: 8,
              kind: 'adr',
              status: 'proposed',
              title: 'ADR: ship Tuesdays',
              issue_key: null,
              labels: [],
              pinned: false,
              date: null,
            }),
          ],
          next_cursor: null,
        },
      },
      [ITEMS]: { status: 200, body: [item()] },
    })
    const { screen } = await renderApp('/p/WEB/documents')

    await expect
      .element(screen.getByRole('heading', { name: 'Documents', level: 1 }))
      .toBeVisible()
    const plan = screen.getByRole('link', { name: /Q3 payments plan/ })
    await expect.element(plan).toBeVisible()
    await expect.element(plan).toHaveTextContent('WEB-1')
    await expect.element(plan).toHaveTextContent('payments')
    const adr = screen.getByRole('link', { name: /ADR: ship Tuesdays/ })
    await expect.element(adr).toBeVisible()
    await expect.element(adr).toHaveTextContent('Proposed')

    await screen.getByRole('button', { name: 'Action items' }).click()
    await expect
      .element(screen.getByRole('heading', { name: 'Overdue' }))
      .toBeVisible()
    await expect.element(screen.getByText('Chase the invoice')).toBeVisible()
    await expect.element(screen.getByText('WEB-12')).toBeVisible()
    await expect.element(screen.getByText(/overdue/)).toBeVisible()
  })

  it('opens a document: its body, dated action items and linked ticket', async () => {
    inProjects({
      [LIST]: { status: 200, body: { items: [summary()], next_cursor: null } },
      'GET /api/projects/WEB/documents/7': {
        status: 200,
        body: {
          ...summary(),
          body: '# Goal\n\nStop losing Fridays.\n',
          children: [],
          items: [item()],
        },
      },
      'GET /api/projects/WEB/documents/7/revisions': { status: 200, body: [] },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await expect
      .element(screen.getByRole('heading', { name: /Q3 payments plan/ }))
      .toBeVisible()
    await expect.element(screen.getByText('Stop losing Fridays.')).toBeVisible()
    await expect
      .element(screen.getByRole('heading', { name: 'Action items' }))
      .toBeVisible()
    await expect.element(screen.getByText('Chase the invoice')).toBeVisible()
    await expect.element(screen.getByText('WEB-12')).toBeVisible()
    await expect.element(screen.getByText(/In progress/)).toBeVisible()
    await expect
      .element(screen.getByRole('heading', { name: 'Version history' }))
      .toBeVisible()
  })
})
