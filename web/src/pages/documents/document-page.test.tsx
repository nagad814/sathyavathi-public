import { beforeEach, describe, expect, it } from 'vitest'
import { page, userEvent } from 'vitest/browser'
import type {
  Document,
  DocumentItem,
  DocumentSummary,
} from '@/shared/api/client'
import { renderApp } from '@/test/render-app'
import { WEB, inProjects, problem, routeOf } from '@/test/stub-api'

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
  pinned: false,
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

const detail = (over: Partial<Document> = {}): Document => ({
  ...summary(),
  body: '# Goal\n\nStop losing Fridays.\n',
  children: [],
  items: [],
  ...over,
})

const item = (over: Partial<DocumentItem> = {}): DocumentItem => ({
  id: 11,
  document_id: 7,
  document_title: 'Q3 payments plan',
  document_kind: 'plan',
  title: 'Send the summary',
  done: false,
  due_date: null,
  issue_id: null,
  issue_key: null,
  issue_summary: null,
  issue_status_name: null,
  issue_status_category: null,
  issue_assignee_name: null,
  issue_done: false,
  position: 0,
  created_at: '2026-12-14T10:00:00Z',
  updated_at: '2026-12-14T10:00:00Z',
  ...over,
})

const DOC = 'GET /api/projects/WEB/documents/7'
const LIST = 'GET /api/projects/WEB/documents'
const REVISIONS = 'GET /api/projects/WEB/documents/7/revisions'
const PATCH = 'PATCH /api/projects/WEB/documents/7'
const DELETE = 'DELETE /api/projects/WEB/documents/7'
const CONVERT = 'POST /api/projects/WEB/documents/7/items/11/convert'
const RESTORE = 'POST /api/projects/WEB/documents/7/revisions/3/restore'

const OTHERS = {
  status: 200,
  body: {
    items: [
      summary(),
      summary({ id: 8, title: 'Payments roadmap' }),
      summary({ id: 9, title: 'Old payments plan' }),
    ],
    next_cursor: null,
  },
}

const REVISION_LIST = [
  {
    id: 3,
    title: 'Q3 payments draft',
    editor_id: 2,
    editor_name: 'Bob Stone',
    created_at: '2026-12-13T10:00:00Z',
  },
]

const bodiesOf = (requests: Request[], route: string) =>
  Promise.all(
    requests
      .filter((request) => routeOf(request) === route)
      .map((request) => request.clone().json())
  )

const replies = (doc: Document = detail()) => ({
  [DOC]: { status: 200, body: doc },
  [LIST]: OTHERS,
  [REVISIONS]: { status: 200, body: [] },
  [PATCH]: {
    status: 200,
    body: async (request: Request) => ({
      ...doc,
      ...(await request.clone().json()),
    }),
  },
})

describe('document page', () => {
  beforeEach(() => page.viewport(1280, 800))

  it('shows a skeleton while the document loads', async () => {
    let release = () => {}
    const held = new Promise<void>((resolve) => (release = resolve))
    inProjects({
      ...replies(),
      [DOC]: { status: 200, body: detail(), until: held },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await expect
      .element(screen.getByRole('status', { name: 'Loading document' }))
      .toBeVisible()
    release()
    await expect
      .element(screen.getByRole('heading', { name: /Q3 payments plan/ }))
      .toBeVisible()
  })

  it('says when the document cannot be loaded, then loads it on retry', async () => {
    let failing = true
    inProjects({
      ...replies(),
      [DOC]: {
        get status() {
          return failing ? 500 : 200
        },
        get body() {
          return failing ? problem(500, 'Boom.') : detail()
        },
      },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await expect
      .element(screen.getByText("Couldn't load this document."))
      .toBeVisible()
    failing = false
    await screen.getByRole('button', { name: 'Retry' }).click()
    await expect
      .element(screen.getByRole('heading', { name: /Q3 payments plan/ }))
      .toBeVisible()
  })

  it('shows where the document sits, what replaced it and what hangs under it', async () => {
    inProjects(
      replies(
        detail({
          icon: '📋',
          body: '   ',
          parent_id: 8,
          parent_title: 'Payments roadmap',
          superseded_by_id: 9,
          superseded_by_title: 'Q4 payments plan',
          updated_by_name: 'Bob Stone',
          children: [
            summary({
              id: 12,
              title: 'Retry policy',
              kind: 'adr',
              status: 'proposed',
              icon: '🔁',
            }),
            summary({ id: 13, title: 'Weekly sync notes', kind: 'meeting' }),
          ],
        })
      )
    )
    const { screen } = await renderApp('/p/WEB/documents/7')

    const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' })
    await expect
      .element(crumbs.getByRole('link', { name: 'Payments roadmap' }))
      .toBeVisible()
    await expect.element(screen.getByText('📋').first()).toBeVisible()
    await expect
      .element(screen.getByRole('link', { name: 'Q4 payments plan' }))
      .toBeVisible()
    await expect.element(screen.getByText(/Superseded by/)).toBeVisible()
    await expect.element(screen.getByText('Nothing written yet.')).toBeVisible()
    await expect
      .element(screen.getByText(/No checklist lines yet/))
      .toBeVisible()
    await expect
      .element(screen.getByRole('heading', { name: 'Sub-documents' }))
      .toBeVisible()
    await expect
      .element(screen.getByRole('link', { name: /Retry policy/ }))
      .toBeVisible()
    await expect
      .element(screen.getByRole('link', { name: /Weekly sync notes/ }))
      .toBeVisible()
    await expect
      .element(screen.getByText('Last saved by Bob Stone'))
      .toBeVisible()
    await expect
      .element(screen.getByText('Payments fail on Fridays'))
      .toBeVisible()
    await expect.element(screen.getByText(/No earlier versions/)).toBeVisible()
  })

  it('opens a fresh document in the editor and saves the title and body', async () => {
    const requests = inProjects(
      replies(detail({ title: 'Untitled', body: '' }))
    )
    const { screen } = await renderApp('/p/WEB/documents/7?edit=true')

    const title = screen.getByRole('textbox', { name: 'Title' })
    await expect.element(title).toHaveValue('Untitled')
    await title.fill('   ')
    await expect
      .element(screen.getByRole('button', { name: 'Save' }))
      .toBeDisabled()
    await title.fill('Launch checklist')
    await screen
      .getByRole('textbox', { name: 'Body' })
      .fill('- [ ] Send the summary · due 2026-12-20')
    await screen.getByRole('button', { name: 'Save' }).click()

    await expect
      .element(screen.getByRole('button', { name: 'Edit' }))
      .toBeVisible()
    await expect
      .poll(() => bodiesOf(requests, PATCH))
      .toEqual([
        {
          title: 'Launch checklist',
          body: '- [ ] Send the summary · due 2026-12-20',
        },
      ])
  })

  it('edits from the Edit button, keeps the text when only one part changes, and cancels', async () => {
    const requests = inProjects(replies())
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Edit' }).click()
    await screen.getByRole('textbox', { name: 'Title' }).fill('Q3 plan')
    await screen.getByRole('button', { name: 'Save' }).click()
    await expect
      .poll(() => bodiesOf(requests, PATCH))
      .toEqual([{ title: 'Q3 plan', body: detail().body }])

    await screen.getByRole('button', { name: 'Edit' }).click()
    await screen.getByRole('button', { name: 'Cancel' }).click()
    await expect
      .element(screen.getByRole('textbox', { name: 'Title' }))
      .not.toBeInTheDocument()
    await expect.element(screen.getByText('Stop losing Fridays.')).toBeVisible()
  })

  it('says why a save failed and keeps the draft open', async () => {
    inProjects({
      ...replies(),
      [PATCH]: { status: 409, body: problem(409, 'Someone saved first.') },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Edit' }).click()
    await screen.getByRole('textbox', { name: 'Title' }).fill('Q3 plan')
    await screen.getByRole('button', { name: 'Save' }).click()

    await expect.element(screen.getByText('Someone saved first.')).toBeVisible()
    await expect
      .element(screen.getByRole('textbox', { name: 'Title' }))
      .toHaveValue('Q3 plan')
  })

  it('changes each property from the side panel', async () => {
    const requests = inProjects(
      replies(detail({ icon: '📋', sprint_id: 4, parent_id: 8 }))
    )
    const { screen } = await renderApp('/p/WEB/documents/7')
    const panel = screen.getByRole('complementary', {
      name: 'Document properties',
    })

    await panel.getByLabelText('Kind').selectOptions('adr')
    await panel.getByLabelText('Status').selectOptions('superseded')
    await panel.getByLabelText('Date').fill('2026-12-20')
    await panel.getByLabelText('Date').fill('')
    const icon = panel.getByLabelText('Icon')
    await icon.fill('🚀')
    await userEvent.tab()
    await icon.fill('  ')
    await userEvent.tab()
    await icon.click()
    await userEvent.tab()
    const labels = panel.getByLabelText('Labels')
    await labels.fill('payments, launch  q3')
    await userEvent.tab()
    await labels.click()
    await userEvent.tab()
    const issue = panel.getByLabelText('Linked issue')
    await issue.fill(' WEB-2 ')
    await userEvent.tab()
    await issue.fill('')
    await userEvent.tab()
    await issue.fill('WEB-1')
    await userEvent.tab()
    await issue.click()
    await userEvent.tab()
    await panel.getByLabelText('Sprint').selectOptions('Sprint 5')
    await panel.getByLabelText('Sprint').selectOptions('No sprint')
    await panel.getByLabelText('Parent document').selectOptions('Top level')
    await panel
      .getByLabelText('Parent document')
      .selectOptions('Payments roadmap')
    await panel.getByLabelText('Supersedes').selectOptions('Old payments plan')
    await panel.getByLabelText('Supersedes').selectOptions('Nothing')
    await panel.getByRole('button', { name: 'Pin in context' }).click()

    await expect
      .poll(() => bodiesOf(requests, PATCH))
      .toEqual([
        { kind: 'adr' },
        { status: 'superseded' },
        { date: '2026-12-20' },
        { date: null },
        { icon: '🚀' },
        { icon: null },
        { labels: ['payments', 'launch', 'q3'] },
        { issue: 'WEB-2' },
        { issue: null },
        { sprint_id: 5 },
        { sprint_id: null },
        { parent_id: null },
        { parent_id: 8 },
        { supersedes_id: 9 },
        { supersedes_id: null },
        { pinned: true },
      ])
    // The document itself is not offered as its own parent.
    await expect
      .element(
        panel.getByLabelText('Parent document').getByRole('option', {
          name: 'Q3 payments plan',
        })
      )
      .not.toBeInTheDocument()
  })

  it('unpins a pinned document', async () => {
    const requests = inProjects(replies(detail({ pinned: true })))
    const { screen } = await renderApp('/p/WEB/documents/7')

    const pin = screen.getByRole('button', { name: 'Pinned in context' })
    await expect.element(pin).toHaveAttribute('aria-pressed', 'true')
    await pin.click()
    await expect
      .poll(() => bodiesOf(requests, PATCH))
      .toEqual([{ pinned: false }])
  })

  it('converts an action item to a ticket', async () => {
    const requests = inProjects({
      ...replies(
        detail({
          items: [
            item(),
            item({
              id: 12,
              title: 'Chase the invoice',
              issue_id: 12,
              issue_key: 'WEB-12',
              issue_status_name: 'In progress',
            }),
          ],
        })
      ),
      [CONVERT]: { status: 200, body: item({ issue_key: 'WEB-13' }) },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await expect.element(screen.getByText('WEB-12')).toBeVisible()
    const convert = screen.getByRole('button', { name: 'Convert to ticket' })
    await convert.click()
    await expect
      .element(screen.getByText('Action item converted to a ticket.'))
      .toBeVisible()
    expect(requests.map(routeOf)).toContain(CONVERT)
  })

  it('says why an action item could not be converted', async () => {
    inProjects({
      ...replies(detail({ items: [item()] })),
      [CONVERT]: { status: 409, body: problem(409, 'Already a ticket.') },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Convert to ticket' }).click()
    await expect.element(screen.getByText('Already a ticket.')).toBeVisible()
  })

  it('shows an earlier version and restores it', async () => {
    let release = () => {}
    const held = new Promise<void>((resolve) => (release = resolve))
    const requests = inProjects({
      ...replies(),
      [REVISIONS]: { status: 200, body: REVISION_LIST },
      'GET /api/projects/WEB/documents/7/revisions/3': {
        status: 200,
        body: {
          ...REVISION_LIST[0],
          body: 'The first draft.',
          kind: 'plan',
          status: 'draft',
        },
        until: held,
      },
      [RESTORE]: { status: 200, body: detail({ version: 3 }) },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await expect.element(screen.getByText('Q3 payments draft')).toBeVisible()
    await expect.element(screen.getByText(/Bob Stone ·/)).toBeVisible()
    const view = screen.getByRole('button', { name: 'View' })
    await view.click()
    await expect.element(view).toHaveAttribute('aria-pressed', 'true')
    release()
    const saved = screen.getByLabelText('Saved version')
    await expect.element(saved).toHaveTextContent('The first draft.')
    await view.click()
    await expect.element(saved).not.toBeInTheDocument()

    await view.click()
    await screen.getByRole('button', { name: 'Restore' }).click()
    await expect
      .element(screen.getByText('This version is live again.'))
      .toBeVisible()
    await expect
      .element(screen.getByLabelText('Saved version'))
      .not.toBeInTheDocument()
    expect(requests.map(routeOf)).toContain(RESTORE)
  })

  it('says why a version could not be restored', async () => {
    inProjects({
      ...replies(),
      [REVISIONS]: { status: 200, body: REVISION_LIST },
      [RESTORE]: { status: 404, body: problem(404, 'That version is gone.') },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Restore' }).click()
    await expect
      .element(screen.getByText('That version is gone.'))
      .toBeVisible()
  })

  it('asks before deleting, then returns to the list', async () => {
    const requests = inProjects({
      ...replies(),
      [DELETE]: { status: 204 },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Delete document' }).click()
    await screen.getByRole('button', { name: 'Keep' }).click()
    await expect
      .element(screen.getByRole('button', { name: 'Confirm delete' }))
      .not.toBeInTheDocument()
    expect(requests.map(routeOf)).not.toContain(DELETE)

    await screen.getByRole('button', { name: 'Delete document' }).click()
    await screen.getByRole('button', { name: 'Confirm delete' }).click()
    await expect
      .element(screen.getByRole('heading', { name: 'Documents', level: 1 }))
      .toBeVisible()
    expect(requests.map(routeOf)).toContain(DELETE)
  })

  it('says why a document could not be deleted', async () => {
    inProjects({
      ...replies(),
      [DELETE]: { status: 403, body: problem(403, 'Only the author can.') },
    })
    const { screen } = await renderApp('/p/WEB/documents/7')

    await screen.getByRole('button', { name: 'Delete document' }).click()
    await screen.getByRole('button', { name: 'Confirm delete' }).click()
    await expect.element(screen.getByText('Only the author can.')).toBeVisible()
  })

  it("lets a member read someone else's document but not change it", async () => {
    inProjects({
      ...replies(
        detail({ author_id: 2, author_name: 'Bob Stone', items: [item()] })
      ),
      'GET /api/projects/WEB': {
        status: 200,
        body: { ...WEB, role: 'member' },
      },
      [REVISIONS]: { status: 200, body: REVISION_LIST },
    })
    const { screen } = await renderApp('/p/WEB/documents/7?edit=true')

    await expect
      .element(screen.getByRole('heading', { name: /Q3 payments plan/ }))
      .toBeVisible()
    await expect
      .element(screen.getByRole('button', { name: 'View' }))
      .toBeVisible()
    await expect
      .element(screen.getByRole('button', { name: 'Edit' }))
      .not.toBeInTheDocument()
    await expect
      .element(screen.getByRole('button', { name: 'Restore' }))
      .not.toBeInTheDocument()
    await expect
      .element(screen.getByRole('button', { name: 'Convert to ticket' }))
      .not.toBeInTheDocument()
    await expect
      .element(screen.getByRole('button', { name: 'Delete document' }))
      .not.toBeInTheDocument()
    await expect.element(screen.getByLabelText('Kind')).toBeDisabled()
    await expect
      .element(screen.getByRole('button', { name: 'Pin in context' }))
      .toBeDisabled()
  })
})
