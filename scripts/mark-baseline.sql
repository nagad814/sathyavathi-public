-- D66: mark a database that ran santi's migrations 0001-0035 as holding the baseline instead.
-- Its schema is already the baseline's, but the server refuses to start on it:
-- "migration 1 was previously applied but has been modified".
--
-- Bring the database to 0.35.1 first (all thirty-five applied), then run this once:
--   psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f scripts/mark-baseline.sql
--
-- One statement: either the whole marking happens or nothing does. It refuses a database that
-- has not run all thirty-five, and one that is already marked. The checksum is the SHA-384 of
-- crates/santi-server/migrations/0001_baseline.sql; a server test keeps the two in step.
DO $$
DECLARE
    baseline bytea := decode(
        'a224755580c0705c4a93c1cbc799cf46b476e037e60edb482a7d469633ef49ab74a8ff129e842b835e358a62b1df3dee',
        'hex'
    );
BEGIN
    IF NOT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = 35 AND success) THEN
        RAISE EXCEPTION
            'this database has not run all 35 migrations (it needs version 35); bring it to 0.35.1 first';
    END IF;
    DELETE FROM _sqlx_migrations;
    INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
    VALUES (1, 'baseline', true, baseline, 0);
END $$;
