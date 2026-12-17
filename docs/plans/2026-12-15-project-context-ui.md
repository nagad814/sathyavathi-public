# Showing project context in the web UI

Status: **built** (2026-12-15). All phases below shipped: header button with unseen badge,
the panel (Recently added + What agents see, search/kind/scope filters, retired toggle),
add/edit/replace/retire/delete + Dream now, and the issue-page section. The design discussion
that follows is kept as the record of why it looks the way it does.

Owner, 2026-12-15: memories exist since D64 over the API, CLI and MCP, but the web UI has no
surface for them — a human cannot see what agents carry into a session, and cannot correct it
without a terminal. This plan designs that surface. No server work is needed for the first
phases: the endpoints (`GET/POST /api/projects/{key}/memories`, `…/{id}` PATCH/DELETE,
`…/retire`, `…/supersede`, `GET /api/projects/{key}/context`) already carry everything below.

## Research

Mobbin was checked through its MCP server (installed 2026-12-15). The relevant shipped
screens:

- [Linear project overview](https://mobbin.com/screens/fed68772-ccc3-48be-8c28-3691a441728b) —
  the main column carries the brief (Background/Goal/Key Features as headed sections), while a
  persistent right rail stacks collapsed sections: Properties (status, priority, lead,
  members, dates, teams, labels), Milestones, Progress, Activity. This two-column
  "document + properties rail" is the dominant project-page shape in the results.
- [Linear project overview](https://mobbin.com/screens/fbe66735-93b3-495b-b071-923d3d5e1bad) —
  same layout with a Latest update card at the top of the main column ("On track" status pill,
  author + relative time, update button): freshness is shown where the eye lands first.
- [Linear project overview](https://mobbin.com/screens/fb59ac32-54a6-4539-8a03-450addb61b6d) —
  milestone detail expands inline in the main column (goal, timeline, deliverables list),
  keeping the rail untouched.
- [Remote project details drawer](https://mobbin.com/screens/a3cd6bab-cdfa-42fc-8477-08732d25d359) —
  selecting a project opens a right slide-over with labelled fields (created by, code, status
  with a coloured dot, dates, description, lead, members) over a dimmed list, dismissed with
  an explicit Close button. The closest shipped analogue to the panel proposed below.
- [Plane projects](https://mobbin.com/screens/675ba224-6259-48bc-9cae-2bd3c712bf55) — project
  navigation lives in the left sidebar as a tree (Overview, Work items, Cycles, Modules,
  Views, Pages, Intake), i.e. project-scoped secondary pages are peers of the work views, not
  settings buried three levels down.

Pattern taken: secondary project content is either a right rail on the project page itself or
a right slide-over from the current view — never a separate app section. Our header button +
sheet follows the Remote/Linear shape; the panel's grouped sections follow Linear's rail.

What the shipped products do:

- **Linear — project overview + details sidebar.** A project has an Overview page (brief
  summary, properties, associated documents/links under "Resources", milestones) beside the
  Issues tab, and a **project details sidebar** toggled with Cmd/Ctrl+I holding properties,
  resources and the progress graph. Lesson: context lives *beside the work*, in a toggleable
  sidebar, not in a separate docs silo you navigate away to.
- **Agent-memory practice** (AAIF, "Agent memory: patterns, tradeoffs, open problems", 2026):
  a memory surface earns trust by showing, per item, its **provenance** (who/what wrote it,
  when), its **scope** (private vs shared), its **current state** (current vs superseded/
  retired), and letting a human answer "what will the agent actually see?" — the article calls
  this visibility into the memory path, without which a wrong memory is undebuggable. It also
  warns that accumulated, unlabelled facts go stale: dated, kind-labelled, pinnable items with
  a retire path are the standard answer.

Our model already has exactly those axes (D64): `kind` (decision/preference/procedure/fact),
`scope` (project/private), `pinned`, optional about-issue, author, timestamps, `retired_at`,
and a context assembly order (pinned → about the issue → about linked issues → search matches
or newest; capped at 50 items / 12,000 chars). The UI is a presentation of those fields plus
the existing CRUD calls — nothing new to decide in the server.

## Design principles

1. **Beside the work.** One entry point in the project header (which every project page —
   board, backlog, reports, people — already shares via `ProjectHeader`), opening a slide-over
   panel. No new route, no new tab to learn.
2. **Show what the agent sees.** The panel's header states the assembly rule in one line, and
   each memory shows author + date + scope, so a reader can judge freshness. Pinned is a
   visible section, not a tooltip flag.
3. **Private means private, visibly.** Your own private memories appear with a lock chip
   ("Only you"); shared ones carry no chip. Other people's private memories never reach the
   page (the API 404s them), so nothing needs redacting client-side.
4. **History is one toggle away.** Retired memories stay readable (`state=retired|all`) behind
   a "Show retired" switch; superseded chains read as history, not as duplicate current facts.

## The panel

Entry: a **Context** button (icon + label, pinned-count badge when > 0) at the end of the
project header's action row. Opens a right-hand `Sheet` on desktop; on phones the bottom
`Sheet`, following the notifications menu's `useIsMobile` pattern exactly.

```
┌ Project context ─────────────────────── ✕ ┐
│ What agents read first in this project.    │
│ [ Search memories…                  ]      │
│ ( All ) Decisions Preferences Facts …      │
│ Project | Mine              [Show retired] │
│ ─────────────────────────────────────────  │
│ 📌 Pinned                                  │
│  · "Deploys go through the staging slot"   │
│    decision · Ana · 2d ago        WEB-12 ⋯ │
│  · "Changelog entries are past tense"      │
│    procedure · Bot (token) · 1w ago     ⋯  │
│ Recent                                     │
│  · "API tokens expire after 90 days"       │
│    fact · 🔒 Only you · You · 3h ago    ⋯  │
│                              [+ Add memory]│
└────────────────────────────────────────────┘
```

- **Search** drives `?q=` (word search, same rules as MCP); kind chips drive `?kind=`;
  the Project/Mine segmented control drives `?scope=` (Mine = your private + your shared).
- Each row: text, kind chip, scope chip when private, about-issue chip (a link to the issue),
  author · relative date, and a `⋯` menu (Pin/Unpin, Edit, Supersede, Retire — shown only
  where the API allows: author or admin; errors surface through the existing toast).
- **Add memory** opens a dialog: textarea with a 2,000-character counter, kind segmented
  control, scope segmented control (Project / Only me), pin switch. From an issue it arrives
  pre-scoped to that issue (phase 3), permanently one click less.

## On the issue page (phase 3)

A "Memories about this issue" section in the issue detail (the `get_issue` response already
carries `memories`; linked issues' memories follow under a disclosure). Same row component,
read-only plus Add. This is where an agent's `get_context` result becomes human-verifiable at
the exact place it will be used.

## Phases

1. **Read.** Context button + badge in `ProjectHeader`; sheet/bottom-sheet panel; search,
   kind chips, scope segmented, pinned/recent grouping, retired toggle; issue chips link out.
   Tests: panel open/search/filter/pin-grouping/empty state, following the
   notifications/sidebar-flyout test patterns. No server change.
2. **Write.** Add-memory dialog; pin toggle; edit dialog; retire with confirm; supersede
   dialog showing old text → new text (the API retires the old one in the same transaction).
3. **Issue page.** Memories section + linked-issue disclosure; Add pre-scoped to the issue.
4. **Polish.** "What agents see" preview: the panel header expands to the live
   `GET …/context` assembly for the current search (pinned first, capped note at 50/12,000),
   so a human sees the exact set an agent gets. Counts per kind in the header badge tooltip.

## Open questions

- Label: "Context" (what it is for) vs "Memory" (what it is). Recommend **Context** — matches
  `get_context` and the `santi context` CLI humans may already know.
- Default scope filter: Project (shared truth) with Mine one tap away, or "Everything I can
  see"? Recommend Project first; private items are personal by definition.
- Whether the badge counts pinned only (recommended) or pinned + about-current-issue on the
  issue page (phase 3 can refine).

## Not in this plan

Entity graphs and LLM auto-summarisation — the remaining D64 ceilings. Semantic search landed
separately (D69): when the operator configures an embedding provider, `list_memories`/`get_context`
already return meaning matches after the word matches, so the panel's search box needs no change
when it ships.
