import { beforeEach, describe, expect, it } from 'vitest'
import { renderApp } from '@/test/render-app'
import { inProjects, routeOf } from '@/test/stub-api'

const now = new Date().toISOString()
const memory = (overrides: Record<string, unknown> = {}) => ({
  id: 1,
  kind: 'fact',
  scope: 'project',
  text: 'Tokens expire after ninety days.',
  issue_key: null,
  issue_summary: null,
  pinned: false,
  author_id: 1,
  author_name: 'Alice',
  created_at: now,
  updated_at: now,
  retired_at: null,
  ...overrides,
})

const PINNED = memory({
  id: 1,
  text: 'Deploys go through the staging slot.',
  kind: 'procedure',
  pinned: true,
})
const RECENT = memory({ id: 2, text: 'Changelog entries are past tense.' })
const ABOUT = memory({
  id: 3,
  text: 'The login redirect loops on expired sessions.',
  kind: 'decision',
  issue_key: 'WEB-1',
  issue_summary: 'Fix the login redirect',
})
const LINKED = memory({
  id: 4,
  text: 'Sessions are refreshed by the auth service.',
  issue_key: 'WEB-2',
  issue_summary: 'Extract session refresh',
})

const replies = {
  'GET /api/projects/WEB/memories': {
    status: 200,
    body: { items: [PINNED, RECENT], next_cursor: null },
  },
  'GET /api/projects/WEB/context': {
    status: 200,
    body: {
      project_key: 'WEB',
      issue_key: null,
      memories: [
        { ...PINNED, reason: 'pinned' },
        { ...RECENT, reason: 'recent' },
      ],
    },
  },
  'POST /api/projects/WEB/memories': {
    status: 201,
    body: (request: Request) => request.clone().json(),
  },
  'POST /api/projects/WEB/memories/dream': {
    status: 200,
    body: { project_key: 'WEB', embedded: 2, retired_duplicates: 1 },
  },
}

beforeEach(() => localStorage.clear())

describe('project context panel', () => {
  it('badges unseen memories and shows recently added plus what agents see', async () => {
    inProjects(replies)
    const { screen } = await renderApp('/p/WEB/board')

    const button = screen.getByRole('button', { name: /Context/ })
    await expect.element(button).toBeVisible()
    await expect.element(screen.getByTestId('context-unseen')).toBeVisible()

    await button.click()
    await expect
      .element(screen.getByRole('heading', { name: 'Project context' }))
      .toBeVisible()
    await expect
      .element(screen.getByText('Changelog entries are past tense.').first())
      .toBeVisible()
    await expect
      .element(screen.getByText('Deploys go through the staging slot.').first())
      .toBeVisible()

    await screen.getByText('What agents see').click()
    await expect.element(screen.getByText('Always included')).toBeVisible()
    await expect.element(screen.getByText(/2 memories/)).toBeVisible()
  })

  it('adds a memory from the panel dialog', async () => {
    const requests = inProjects(replies)
    const { screen } = await renderApp('/p/WEB/board')

    await screen.getByRole('button', { name: /Context/ }).click()
    await screen.getByRole('button', { name: 'Add memory' }).click()
    await screen
      .getByLabelText('Memory', { exact: true })
      .fill('Standups are async on Fridays.')
    await screen
      .getByRole('dialog', { name: 'Add memory' })
      .getByRole('button', { name: 'Add memory' })
      .click()

    await expect
      .element(screen.getByRole('heading', { name: 'Project context' }))
      .toBeVisible()
    expect(requests.map(routeOf)).toContain('POST /api/projects/WEB/memories')
  })

  it('dreams on demand as an admin and reports the counts', async () => {
    inProjects(replies)
    const { screen } = await renderApp('/p/WEB/board')

    await screen.getByRole('button', { name: /Context/ }).click()
    await screen.getByRole('button', { name: /Dream now/ }).click()

    await expect
      .element(
        screen.getByText(
          'Dreaming done: embedded 2 memories, retired 1 duplicates.'
        )
      )
      .toBeVisible()
  })

  it('shows the memories about an issue and its linked issues', async () => {
    inProjects({
      ...replies,
      'GET /api/projects/WEB/memories': {
        status: 200,
        body: { items: [ABOUT], next_cursor: null },
      },
      'GET /api/projects/WEB/context': {
        status: 200,
        body: {
          project_key: 'WEB',
          issue_key: 'WEB-1',
          memories: [
            { ...ABOUT, reason: 'issue' },
            { ...LINKED, reason: 'linked' },
          ],
        },
      },
    })
    const { screen } = await renderApp('/p/WEB/issues/1')

    await expect
      .element(
        screen.getByRole('heading', { name: 'Memories about this issue' })
      )
      .toBeVisible()
    await expect
      .element(
        screen.getByText('The login redirect loops on expired sessions.')
      )
      .toBeVisible()
    await screen.getByText('About linked issues').click()
    await expect
      .element(screen.getByText('Sessions are refreshed by the auth service.'))
      .toBeVisible()
  })
})
