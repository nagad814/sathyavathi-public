-- D66: the whole schema in one migration, the baseline of this repository. It takes the place of
-- santi's migrations 0001-0035, so the counter starts again here and the next one is 0002. The
-- text is the schema pg_dump returns from an empty database that had run all thirty-five, with
-- the schema prefix left off as those migrations wrote theirs. A database that already ran the
-- old ones needs this marked as applied; see the upgrade notes of this release in CHANGELOG.md.
-- The next migration goes in its own file, numbered 0002 (D27).

-- Extensions
--

CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Tables, their identity columns and sequences
--

CREATE TABLE app_user (
    id bigint NOT NULL,
    email text NOT NULL,
    display_name text NOT NULL,
    password_hash text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    deleted_at timestamp with time zone,
    theme text DEFAULT 'system'::text NOT NULL,
    time_zone text,
    tour_seen_at timestamp with time zone,
    language text DEFAULT 'en'::text NOT NULL,
    CONSTRAINT app_user_display_name_check CHECK (((length(display_name) >= 1) AND (length(display_name) <= 100))),
    CONSTRAINT app_user_email_check CHECK ((email = lower(email))),
    CONSTRAINT app_user_erased_email CHECK (((deleted_at IS NULL) = (strpos(email, '@'::text) > 0))),
    CONSTRAINT app_user_language_check CHECK ((language = 'en'::text)),
    CONSTRAINT app_user_theme_check CHECK ((theme = ANY (ARRAY['light'::text, 'dark'::text, 'system'::text])))
);

ALTER TABLE app_user ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME app_user_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE attachment (
    id bigint NOT NULL,
    issue_id bigint NOT NULL,
    comment_id bigint,
    uploader_id bigint NOT NULL,
    file_name text NOT NULL,
    content_type text NOT NULL,
    size_bytes bigint NOT NULL,
    storage_key text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT attachment_file_name_check CHECK (((char_length(file_name) >= 1) AND (char_length(file_name) <= 255))),
    CONSTRAINT attachment_size_bytes_check CHECK ((size_bytes >= 0))
);

ALTER TABLE attachment ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME attachment_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE auth_token (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    kind text NOT NULL,
    name text,
    token_hash bytea NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    expires_at timestamp with time zone,
    last_used_at timestamp with time zone DEFAULT now() NOT NULL,
    client text,
    CONSTRAINT auth_token_check CHECK (((kind <> 'session'::text) OR (expires_at IS NOT NULL))),
    CONSTRAINT auth_token_check1 CHECK (((kind <> 'api'::text) OR ((name IS NOT NULL) AND (expires_at IS NULL)))),
    CONSTRAINT auth_token_client_check CHECK ((char_length(client) <= 60)),
    CONSTRAINT auth_token_kind_check CHECK ((kind = ANY (ARRAY['session'::text, 'api'::text]))),
    CONSTRAINT auth_token_name_check CHECK (((length(name) >= 1) AND (length(name) <= 100)))
);

ALTER TABLE auth_token ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME auth_token_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE board (
    id bigint NOT NULL,
    project_id bigint NOT NULL,
    board_type text NOT NULL,
    done_window_days integer,
    next_sprint_number bigint DEFAULT 1 NOT NULL,
    sprint_length text,
    CONSTRAINT board_board_type_check CHECK ((board_type = ANY (ARRAY['scrum'::text, 'kanban'::text]))),
    CONSTRAINT board_done_window_days_check CHECK ((done_window_days = ANY (ARRAY[7, 14, 30]))),
    CONSTRAINT board_sprint_length_check CHECK ((sprint_length ~ '^(4h|1d|1w|2w|1m|[1-9][0-9]{0,6})$'::text))
);

CREATE TABLE board_column (
    id bigint NOT NULL,
    board_id bigint NOT NULL,
    name text NOT NULL,
    "position" integer NOT NULL,
    wip_limit integer,
    CONSTRAINT board_column_name_check CHECK (((length(name) >= 1) AND (length(name) <= 60))),
    CONSTRAINT board_column_wip_limit_check CHECK ((wip_limit > 0))
);

ALTER TABLE board_column ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME board_column_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

ALTER TABLE board ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME board_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE invite (
    id bigint NOT NULL,
    project_id bigint NOT NULL,
    role text NOT NULL,
    token_hash bytea NOT NULL,
    created_by bigint NOT NULL,
    expires_at timestamp with time zone NOT NULL,
    used_at timestamp with time zone,
    max_uses integer DEFAULT 1 NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT invite_max_uses_check CHECK (((max_uses >= 1) AND (max_uses <= 50))),
    CONSTRAINT invite_role_check CHECK ((role = ANY (ARRAY['admin'::text, 'member'::text])))
);

ALTER TABLE invite ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME invite_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE invite_use (
    invite_id bigint NOT NULL,
    user_id bigint NOT NULL,
    used_at timestamp with time zone DEFAULT now() NOT NULL
);

CREATE TABLE issue (
    id bigint NOT NULL,
    project_id bigint NOT NULL,
    number bigint NOT NULL,
    issue_type text NOT NULL,
    summary text NOT NULL,
    description text DEFAULT ''::text NOT NULL,
    priority text DEFAULT 'medium'::text NOT NULL,
    status_id bigint NOT NULL,
    assignee_id bigint,
    reporter_id bigint NOT NULL,
    points double precision,
    labels text[] DEFAULT '{}'::text[] NOT NULL,
    parent_id bigint,
    sprint_id bigint,
    rank text NOT NULL COLLATE pg_catalog."C",
    done_at timestamp with time zone,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    external_source text,
    external_key text,
    CONSTRAINT issue_check CHECK (((issue_type <> 'subtask'::text) OR ((points IS NULL) AND (parent_id IS NOT NULL)))),
    CONSTRAINT issue_check1 CHECK (((issue_type <> 'epic'::text) OR (parent_id IS NULL))),
    CONSTRAINT issue_description_length CHECK ((length(description) <= 65536)),
    CONSTRAINT issue_external_both CHECK (((external_source IS NULL) = (external_key IS NULL))),
    CONSTRAINT issue_external_key_check CHECK (((length(external_key) >= 1) AND (length(external_key) <= 255))),
    CONSTRAINT issue_external_source_check CHECK ((external_source = ANY (ARRAY['jira'::text, 'linear'::text]))),
    CONSTRAINT issue_issue_type_check CHECK ((issue_type = ANY (ARRAY['epic'::text, 'story'::text, 'task'::text, 'bug'::text, 'subtask'::text]))),
    CONSTRAINT issue_points_check CHECK ((points >= (0)::double precision)),
    CONSTRAINT issue_priority_check CHECK ((priority = ANY (ARRAY['urgent'::text, 'high'::text, 'medium'::text, 'low'::text]))),
    CONSTRAINT issue_summary_check CHECK (((length(summary) >= 1) AND (length(summary) <= 255)))
);

CREATE TABLE issue_activity (
    user_id bigint NOT NULL,
    issue_id bigint NOT NULL,
    viewed_at timestamp with time zone,
    worked_at timestamp with time zone
);

CREATE TABLE issue_comment (
    id bigint NOT NULL,
    issue_id bigint NOT NULL,
    author_id bigint NOT NULL,
    body text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    edited_at timestamp with time zone,
    edited_by bigint,
    CONSTRAINT issue_comment_body_check CHECK (((length(body) >= 1) AND (length(body) <= 65536))),
    CONSTRAINT issue_comment_edited_check CHECK (((edited_at IS NULL) = (edited_by IS NULL)))
);

ALTER TABLE issue_comment ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME issue_comment_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

ALTER TABLE issue ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME issue_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE issue_link (
    id bigint NOT NULL,
    source_id bigint NOT NULL,
    target_id bigint NOT NULL,
    link_type text NOT NULL,
    created_by bigint NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT issue_link_check CHECK ((source_id <> target_id)),
    CONSTRAINT issue_link_link_type_check CHECK ((link_type = ANY (ARRAY['blocks'::text, 'relates'::text, 'duplicates'::text, 'clones'::text])))
);

ALTER TABLE issue_link ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME issue_link_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE issue_star (
    user_id bigint NOT NULL,
    issue_id bigint NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);

CREATE TABLE legal_acceptance (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    document text NOT NULL,
    version text NOT NULL,
    text_hash text,
    accepted_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT legal_acceptance_document_check CHECK ((document = ANY (ARRAY['terms'::text, 'privacy'::text, 'age'::text]))),
    CONSTRAINT legal_acceptance_version_check CHECK (((length(version) >= 1) AND (length(version) <= 40)))
);

ALTER TABLE legal_acceptance ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME legal_acceptance_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE member (
    project_id bigint NOT NULL,
    user_id bigint NOT NULL,
    role text NOT NULL,
    starred_at timestamp with time zone,
    visited_at timestamp with time zone,
    CONSTRAINT member_role_check CHECK ((role = ANY (ARRAY['admin'::text, 'member'::text])))
);

CREATE TABLE memory (
    id bigint NOT NULL,
    project_id bigint NOT NULL,
    author_id bigint NOT NULL,
    scope text NOT NULL,
    kind text DEFAULT 'fact'::text NOT NULL,
    text text NOT NULL,
    issue_id bigint,
    pinned boolean DEFAULT false NOT NULL,
    retired_at timestamp with time zone,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT memory_kind_check CHECK ((kind = ANY (ARRAY['decision'::text, 'preference'::text, 'procedure'::text, 'fact'::text]))),
    CONSTRAINT memory_scope_check CHECK ((scope = ANY (ARRAY['project'::text, 'private'::text]))),
    CONSTRAINT memory_text_check CHECK (((char_length(text) >= 1) AND (char_length(text) <= 2000)))
);

ALTER TABLE memory ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME memory_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE notification (
    id bigint NOT NULL,
    recipient_id bigint NOT NULL,
    actor_id bigint NOT NULL,
    kind text NOT NULL,
    project_id bigint NOT NULL,
    issue_id bigint NOT NULL,
    comment_id bigint,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    read_at timestamp with time zone,
    CONSTRAINT notification_kind_check CHECK ((kind = ANY (ARRAY['mention'::text, 'assigned'::text, 'comment'::text])))
);

ALTER TABLE notification ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME notification_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE password_reset (
    user_id bigint NOT NULL,
    token_hash bytea NOT NULL,
    expires_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);

CREATE TABLE project (
    id bigint NOT NULL,
    key text NOT NULL,
    name text NOT NULL,
    next_issue_number bigint DEFAULT 1 NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    archived_at timestamp with time zone,
    archived_by bigint,
    trashed_at timestamp with time zone,
    trashed_by bigint,
    CONSTRAINT project_key_check CHECK ((key ~ '^[A-Z][A-Z0-9]{1,9}$'::text)),
    CONSTRAINT project_lifecycle_one_state CHECK (((archived_at IS NULL) OR (trashed_at IS NULL))),
    CONSTRAINT project_name_check CHECK (((length(name) >= 1) AND (length(name) <= 100)))
);

ALTER TABLE project ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME project_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE project_key_alias (
    key text NOT NULL,
    project_id bigint NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT project_key_alias_key_check CHECK ((key ~ '^[A-Z][A-Z0-9]{1,9}$'::text))
);

CREATE TABLE sprint (
    id bigint NOT NULL,
    board_id bigint NOT NULL,
    name text NOT NULL,
    goal text DEFAULT ''::text NOT NULL,
    state text DEFAULT 'future'::text NOT NULL,
    starts_at timestamp with time zone,
    ends_at timestamp with time zone,
    started_at timestamp with time zone,
    closed_at timestamp with time zone,
    CONSTRAINT sprint_check1 CHECK (((state = 'future'::text) OR ((starts_at IS NOT NULL) AND (ends_at IS NOT NULL) AND (started_at IS NOT NULL)))),
    CONSTRAINT sprint_check2 CHECK (((state = 'closed'::text) = (closed_at IS NOT NULL))),
    CONSTRAINT sprint_ends_after_start CHECK ((ends_at > starts_at)),
    CONSTRAINT sprint_goal_check CHECK ((length(goal) <= 1000)),
    CONSTRAINT sprint_name_check CHECK (((length(name) >= 1) AND (length(name) <= 100))),
    CONSTRAINT sprint_state_check CHECK ((state = ANY (ARRAY['future'::text, 'active'::text, 'closed'::text])))
);

ALTER TABLE sprint ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME sprint_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

CREATE TABLE sprint_issue (
    sprint_id bigint NOT NULL,
    issue_id bigint,
    added_after_start boolean NOT NULL,
    points_at_start double precision,
    outcome text,
    points_at_close double precision,
    CONSTRAINT sprint_issue_outcome_check CHECK ((outcome = ANY (ARRAY['completed'::text, 'not_completed'::text, 'removed'::text])))
);

CREATE TABLE status (
    id bigint NOT NULL,
    project_id bigint NOT NULL,
    name text NOT NULL,
    category text NOT NULL,
    column_id bigint,
    CONSTRAINT status_category_check CHECK ((category = ANY (ARRAY['todo'::text, 'in_progress'::text, 'done'::text]))),
    CONSTRAINT status_name_check CHECK (((length(name) >= 1) AND (length(name) <= 60)))
);

ALTER TABLE status ALTER COLUMN id ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME status_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);

-- Functions
--

CREATE FUNCTION issue_comment_touch_issue() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    UPDATE issue SET updated_at = now() WHERE id = NEW.issue_id;
    RETURN NULL;
END $$;

CREATE FUNCTION issue_touch() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END $$;

CREATE FUNCTION issue_touch_parent() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    IF TG_OP <> 'DELETE' THEN
        UPDATE issue SET updated_at = now() WHERE id = NEW.parent_id;
    END IF;
    IF TG_OP <> 'INSERT' THEN
        UPDATE issue SET updated_at = now() WHERE id = OLD.parent_id;
    END IF;
    RETURN NULL;
END $$;

CREATE FUNCTION legal_acceptance_append_only() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
    RAISE EXCEPTION 'legal_acceptance is append only';
END;
$$;

CREATE FUNCTION resolve_project_key(wanted text) RETURNS bigint
    LANGUAGE sql STABLE
    AS $$
    SELECT coalesce((SELECT id FROM project WHERE key = wanted),
                    (SELECT project_id FROM project_key_alias WHERE key = wanted))
$$;

-- Keys and checks
--

ALTER TABLE ONLY app_user
    ADD CONSTRAINT app_user_email_key UNIQUE (email);

ALTER TABLE ONLY app_user
    ADD CONSTRAINT app_user_pkey PRIMARY KEY (id);

ALTER TABLE ONLY attachment
    ADD CONSTRAINT attachment_pkey PRIMARY KEY (id);

ALTER TABLE ONLY attachment
    ADD CONSTRAINT attachment_storage_key_key UNIQUE (storage_key);

ALTER TABLE ONLY auth_token
    ADD CONSTRAINT auth_token_pkey PRIMARY KEY (id);

ALTER TABLE ONLY auth_token
    ADD CONSTRAINT auth_token_token_hash_key UNIQUE (token_hash);

ALTER TABLE ONLY board_column
    ADD CONSTRAINT board_column_pkey PRIMARY KEY (id);

ALTER TABLE ONLY board_column
    ADD CONSTRAINT board_column_position_key UNIQUE (board_id, "position") DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY board
    ADD CONSTRAINT board_pkey PRIMARY KEY (id);

ALTER TABLE ONLY board
    ADD CONSTRAINT board_project_id_key UNIQUE (project_id);

ALTER TABLE ONLY invite
    ADD CONSTRAINT invite_pkey PRIMARY KEY (id);

ALTER TABLE ONLY invite
    ADD CONSTRAINT invite_token_hash_key UNIQUE (token_hash);

ALTER TABLE ONLY invite_use
    ADD CONSTRAINT invite_use_pkey PRIMARY KEY (invite_id, user_id);

ALTER TABLE ONLY issue_activity
    ADD CONSTRAINT issue_activity_pkey PRIMARY KEY (user_id, issue_id);

ALTER TABLE ONLY issue_comment
    ADD CONSTRAINT issue_comment_issue_id_id_key UNIQUE (issue_id, id);

ALTER TABLE ONLY issue_comment
    ADD CONSTRAINT issue_comment_pkey PRIMARY KEY (id);

ALTER TABLE ONLY issue_link
    ADD CONSTRAINT issue_link_pkey PRIMARY KEY (id);

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_pkey PRIMARY KEY (id);

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_project_id_number_key UNIQUE (project_id, number);

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_project_id_rank_key UNIQUE (project_id, rank);

ALTER TABLE ONLY issue_star
    ADD CONSTRAINT issue_star_pkey PRIMARY KEY (user_id, issue_id);

ALTER TABLE ONLY legal_acceptance
    ADD CONSTRAINT legal_acceptance_pkey PRIMARY KEY (id);

ALTER TABLE ONLY member
    ADD CONSTRAINT member_pkey PRIMARY KEY (project_id, user_id);

ALTER TABLE ONLY memory
    ADD CONSTRAINT memory_pkey PRIMARY KEY (id);

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_pkey PRIMARY KEY (id);

ALTER TABLE ONLY password_reset
    ADD CONSTRAINT password_reset_pkey PRIMARY KEY (user_id);

ALTER TABLE ONLY password_reset
    ADD CONSTRAINT password_reset_token_hash_key UNIQUE (token_hash);

ALTER TABLE ONLY project_key_alias
    ADD CONSTRAINT project_key_alias_pkey PRIMARY KEY (key);

ALTER TABLE ONLY project
    ADD CONSTRAINT project_key_key UNIQUE (key);

ALTER TABLE ONLY project
    ADD CONSTRAINT project_pkey PRIMARY KEY (id);

ALTER TABLE ONLY sprint_issue
    ADD CONSTRAINT sprint_issue_sprint_issue_key UNIQUE (sprint_id, issue_id);

ALTER TABLE ONLY sprint
    ADD CONSTRAINT sprint_pkey PRIMARY KEY (id);

ALTER TABLE ONLY status
    ADD CONSTRAINT status_pkey PRIMARY KEY (id);

ALTER TABLE ONLY status
    ADD CONSTRAINT status_project_id_name_key UNIQUE (project_id, name);

-- Foreign keys
--

ALTER TABLE ONLY attachment
    ADD CONSTRAINT attachment_issue_id_comment_id_fkey FOREIGN KEY (issue_id, comment_id) REFERENCES issue_comment(issue_id, id) ON DELETE CASCADE;

ALTER TABLE ONLY attachment
    ADD CONSTRAINT attachment_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY attachment
    ADD CONSTRAINT attachment_uploader_id_fkey FOREIGN KEY (uploader_id) REFERENCES app_user(id);

ALTER TABLE ONLY auth_token
    ADD CONSTRAINT auth_token_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY board_column
    ADD CONSTRAINT board_column_board_id_fkey FOREIGN KEY (board_id) REFERENCES board(id) ON DELETE CASCADE;

ALTER TABLE ONLY board
    ADD CONSTRAINT board_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY invite
    ADD CONSTRAINT invite_created_by_fkey FOREIGN KEY (created_by) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY invite
    ADD CONSTRAINT invite_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY invite_use
    ADD CONSTRAINT invite_use_invite_id_fkey FOREIGN KEY (invite_id) REFERENCES invite(id) ON DELETE CASCADE;

ALTER TABLE ONLY invite_use
    ADD CONSTRAINT invite_use_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue_activity
    ADD CONSTRAINT issue_activity_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue_activity
    ADD CONSTRAINT issue_activity_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_assignee_id_fkey FOREIGN KEY (assignee_id) REFERENCES app_user(id) ON DELETE SET NULL;

ALTER TABLE ONLY issue_comment
    ADD CONSTRAINT issue_comment_author_id_fkey FOREIGN KEY (author_id) REFERENCES app_user(id);

ALTER TABLE ONLY issue_comment
    ADD CONSTRAINT issue_comment_edited_by_fkey FOREIGN KEY (edited_by) REFERENCES app_user(id);

ALTER TABLE ONLY issue_comment
    ADD CONSTRAINT issue_comment_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue_link
    ADD CONSTRAINT issue_link_created_by_fkey FOREIGN KEY (created_by) REFERENCES app_user(id);

ALTER TABLE ONLY issue_link
    ADD CONSTRAINT issue_link_source_id_fkey FOREIGN KEY (source_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue_link
    ADD CONSTRAINT issue_link_target_id_fkey FOREIGN KEY (target_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_parent_id_fkey FOREIGN KEY (parent_id) REFERENCES issue(id) ON DELETE SET NULL;

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_reporter_id_fkey FOREIGN KEY (reporter_id) REFERENCES app_user(id);

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_sprint_fk FOREIGN KEY (sprint_id) REFERENCES sprint(id) ON DELETE SET NULL;

ALTER TABLE ONLY issue_star
    ADD CONSTRAINT issue_star_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue_star
    ADD CONSTRAINT issue_star_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY issue
    ADD CONSTRAINT issue_status_id_fkey FOREIGN KEY (status_id) REFERENCES status(id);

ALTER TABLE ONLY legal_acceptance
    ADD CONSTRAINT legal_acceptance_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id);

ALTER TABLE ONLY member
    ADD CONSTRAINT member_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY member
    ADD CONSTRAINT member_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY memory
    ADD CONSTRAINT memory_author_id_fkey FOREIGN KEY (author_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY memory
    ADD CONSTRAINT memory_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE SET NULL;

ALTER TABLE ONLY memory
    ADD CONSTRAINT memory_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_actor_id_fkey FOREIGN KEY (actor_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_comment_id_fkey FOREIGN KEY (comment_id) REFERENCES issue_comment(id) ON DELETE CASCADE;

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE CASCADE;

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY notification
    ADD CONSTRAINT notification_recipient_id_fkey FOREIGN KEY (recipient_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY password_reset
    ADD CONSTRAINT password_reset_user_id_fkey FOREIGN KEY (user_id) REFERENCES app_user(id) ON DELETE CASCADE;

ALTER TABLE ONLY project
    ADD CONSTRAINT project_archived_by_fkey FOREIGN KEY (archived_by) REFERENCES app_user(id) ON DELETE SET NULL;

ALTER TABLE ONLY project_key_alias
    ADD CONSTRAINT project_key_alias_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

ALTER TABLE ONLY project
    ADD CONSTRAINT project_trashed_by_fkey FOREIGN KEY (trashed_by) REFERENCES app_user(id) ON DELETE SET NULL;

ALTER TABLE ONLY sprint
    ADD CONSTRAINT sprint_board_id_fkey FOREIGN KEY (board_id) REFERENCES board(id) ON DELETE CASCADE;

ALTER TABLE ONLY sprint_issue
    ADD CONSTRAINT sprint_issue_issue_id_fkey FOREIGN KEY (issue_id) REFERENCES issue(id) ON DELETE SET NULL;

ALTER TABLE ONLY sprint_issue
    ADD CONSTRAINT sprint_issue_sprint_id_fkey FOREIGN KEY (sprint_id) REFERENCES sprint(id) ON DELETE CASCADE;

ALTER TABLE ONLY status
    ADD CONSTRAINT status_column_id_fkey FOREIGN KEY (column_id) REFERENCES board_column(id);

ALTER TABLE ONLY status
    ADD CONSTRAINT status_project_id_fkey FOREIGN KEY (project_id) REFERENCES project(id) ON DELETE CASCADE;

-- Indexes
--

CREATE INDEX attachment_comment_idx ON attachment USING btree (comment_id) WHERE (comment_id IS NOT NULL);

CREATE INDEX attachment_issue_idx ON attachment USING btree (issue_id, id);

CREATE INDEX auth_token_user_kind_idx ON auth_token USING btree (user_id, kind);

CREATE INDEX invite_project_idx ON invite USING btree (project_id);

CREATE INDEX invite_use_user_id ON invite_use USING btree (user_id);

CREATE INDEX issue_activity_issue_idx ON issue_activity USING btree (issue_id);

CREATE INDEX issue_assignee_idx ON issue USING btree (project_id, assignee_id);

CREATE INDEX issue_assignee_only_idx ON issue USING btree (assignee_id) WHERE (assignee_id IS NOT NULL);

CREATE UNIQUE INDEX issue_external_key_idx ON issue USING btree (project_id, external_source, external_key) WHERE (external_key IS NOT NULL);

CREATE INDEX issue_labels_idx ON issue USING gin (labels);

CREATE UNIQUE INDEX issue_link_pair_key ON issue_link USING btree (LEAST(source_id, target_id), GREATEST(source_id, target_id), link_type);

CREATE INDEX issue_link_source_idx ON issue_link USING btree (source_id);

CREATE INDEX issue_link_target_idx ON issue_link USING btree (target_id);

CREATE INDEX issue_parent_idx ON issue USING btree (parent_id);

CREATE INDEX issue_project_id_idx ON issue USING btree (project_id, id);

CREATE INDEX issue_project_type_idx ON issue USING btree (project_id, issue_type);

CREATE INDEX issue_sprint_idx ON issue USING btree (sprint_id);

CREATE INDEX issue_star_issue_idx ON issue_star USING btree (issue_id);

CREATE INDEX issue_status_idx ON issue USING btree (status_id);

CREATE INDEX issue_summary_trgm_idx ON issue USING gin (summary gin_trgm_ops);

CREATE INDEX legal_acceptance_user_idx ON legal_acceptance USING btree (user_id, document, version);

CREATE INDEX member_user_idx ON member USING btree (user_id);

CREATE UNIQUE INDEX memory_current_text_key ON memory USING btree (project_id, md5(text), (
CASE
    WHEN (scope = 'private'::text) THEN author_id
    ELSE (0)::bigint
END)) WHERE (retired_at IS NULL);

CREATE INDEX memory_issue_idx ON memory USING btree (issue_id) WHERE (issue_id IS NOT NULL);

CREATE INDEX memory_project_idx ON memory USING btree (project_id, id DESC);

CREATE INDEX memory_text_trgm_idx ON memory USING gin (text gin_trgm_ops);

CREATE INDEX notification_actor_idx ON notification USING btree (actor_id);

CREATE INDEX notification_comment_idx ON notification USING btree (comment_id) WHERE (comment_id IS NOT NULL);

CREATE INDEX notification_issue_idx ON notification USING btree (issue_id);

CREATE INDEX notification_list_idx ON notification USING btree (recipient_id, id DESC);

CREATE INDEX notification_project_idx ON notification USING btree (project_id);

CREATE INDEX notification_recipient_idx ON notification USING btree (recipient_id, read_at, id DESC);

CREATE INDEX project_key_alias_project ON project_key_alias USING btree (project_id, created_at DESC);

CREATE INDEX sprint_board_idx ON sprint USING btree (board_id, id);

CREATE INDEX sprint_issue_issue_idx ON sprint_issue USING btree (issue_id);

CREATE UNIQUE INDEX sprint_one_active_per_board ON sprint USING btree (board_id) WHERE (state = 'active'::text);

CREATE INDEX status_column_idx ON status USING btree (column_id);

-- Triggers
--

CREATE TRIGGER issue_comment_touch_issue AFTER INSERT ON issue_comment FOR EACH ROW EXECUTE FUNCTION issue_comment_touch_issue();

CREATE TRIGGER issue_touch BEFORE UPDATE ON issue FOR EACH ROW WHEN (((old.* IS DISTINCT FROM new.*) AND (old.updated_at = new.updated_at))) EXECUTE FUNCTION issue_touch();

CREATE TRIGGER issue_touch_parent_on_delete AFTER DELETE ON issue FOR EACH ROW WHEN ((old.parent_id IS NOT NULL)) EXECUTE FUNCTION issue_touch_parent();

CREATE TRIGGER issue_touch_parent_on_insert AFTER INSERT ON issue FOR EACH ROW WHEN ((new.parent_id IS NOT NULL)) EXECUTE FUNCTION issue_touch_parent();

CREATE TRIGGER issue_touch_parent_on_update AFTER UPDATE OF parent_id ON issue FOR EACH ROW WHEN ((old.parent_id IS DISTINCT FROM new.parent_id)) EXECUTE FUNCTION issue_touch_parent();

CREATE TRIGGER legal_acceptance_append_only BEFORE DELETE OR UPDATE ON legal_acceptance FOR EACH ROW EXECUTE FUNCTION legal_acceptance_append_only();

CREATE TRIGGER legal_acceptance_no_truncate BEFORE TRUNCATE ON legal_acceptance FOR EACH STATEMENT EXECUTE FUNCTION legal_acceptance_append_only();
