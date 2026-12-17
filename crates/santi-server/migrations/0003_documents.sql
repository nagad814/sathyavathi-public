-- D70: project documents (plans, ADRs and general documents). Rich Markdown like issue
-- descriptions (65,536 characters), nested under a parent document and linked to the issue
-- or sprint they plan or record, so the project context can gather them with the memories.
CREATE TABLE document (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id bigint NOT NULL REFERENCES project(id) ON DELETE CASCADE,
    author_id bigint NOT NULL REFERENCES app_user(id) ON DELETE CASCADE,
    updated_by_id bigint REFERENCES app_user(id) ON DELETE SET NULL,
    parent_id bigint REFERENCES document(id) ON DELETE SET NULL,
    issue_id bigint REFERENCES issue(id) ON DELETE SET NULL,
    sprint_id bigint REFERENCES sprint(id) ON DELETE SET NULL,
    supersedes_id bigint REFERENCES document(id) ON DELETE SET NULL,
    kind text NOT NULL DEFAULT 'document',
    status text NOT NULL DEFAULT 'draft',
    title text NOT NULL,
    body text NOT NULL DEFAULT '',
    icon text,
    labels text[] NOT NULL DEFAULT '{}',
    pinned boolean NOT NULL DEFAULT false,
    date date,
    version bigint NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT document_kind_check CHECK (kind IN ('plan', 'adr', 'meeting', 'document')),
    CONSTRAINT document_status_check CHECK (status IN ('draft', 'proposed', 'accepted', 'deprecated', 'superseded', 'archived')),
    CONSTRAINT document_title_check CHECK (char_length(title) >= 1 AND char_length(title) <= 200),
    CONSTRAINT document_body_check CHECK (char_length(body) <= 65536),
    CONSTRAINT document_not_own_parent_check CHECK (parent_id IS NULL OR parent_id <> id),
    CONSTRAINT document_not_own_supersedes_check CHECK (supersedes_id IS NULL OR supersedes_id <> id)
);
CREATE INDEX document_project_idx ON document (project_id, id DESC);
CREATE INDEX document_parent_idx ON document (parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX document_issue_idx ON document (issue_id) WHERE issue_id IS NOT NULL;
CREATE INDEX document_sprint_idx ON document (sprint_id) WHERE sprint_id IS NOT NULL;
CREATE INDEX document_supersedes_idx ON document (supersedes_id) WHERE supersedes_id IS NOT NULL;
CREATE INDEX document_title_trgm_idx ON document USING gin (title gin_trgm_ops);
CREATE INDEX document_body_trgm_idx ON document USING gin (body gin_trgm_ops);
CREATE INDEX document_labels_idx ON document USING gin (labels);

-- D70: every saved version of a document's title, kind, status and body, newest last;
-- restoring one saves the live copy first, so nothing is lost.
CREATE TABLE document_revision (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    document_id bigint NOT NULL REFERENCES document(id) ON DELETE CASCADE,
    editor_id bigint NOT NULL REFERENCES app_user(id) ON DELETE CASCADE,
    kind text NOT NULL,
    status text NOT NULL,
    title text NOT NULL,
    body text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT document_revision_kind_check CHECK (kind IN ('plan', 'adr', 'meeting', 'document')),
    CONSTRAINT document_revision_status_check CHECK (status IN ('draft', 'proposed', 'accepted', 'deprecated', 'superseded', 'archived'))
);
CREATE INDEX document_revision_document_idx ON document_revision (document_id, id DESC);

-- D71: the checklist lines of a document body as follow-ups. A line `- [ ] Chase the invoice
-- due 2026-12-20` is an item with that due date; converting it creates the ticket and writes
-- its key back onto the line, so the document and the board stay in step.
CREATE TABLE document_item (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    document_id bigint NOT NULL REFERENCES document(id) ON DELETE CASCADE,
    issue_id bigint REFERENCES issue(id) ON DELETE SET NULL,
    title text NOT NULL,
    done boolean NOT NULL DEFAULT false,
    due_date date,
    position bigint NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT document_item_title_check CHECK (char_length(title) >= 1 AND char_length(title) <= 500)
);
CREATE INDEX document_item_document_idx ON document_item (document_id, position, id);
CREATE INDEX document_item_issue_idx ON document_item (issue_id) WHERE issue_id IS NOT NULL;
CREATE INDEX document_item_due_idx ON document_item (due_date) WHERE due_date IS NOT NULL AND NOT done;
CREATE INDEX document_date_idx ON document (date) WHERE date IS NOT NULL;
