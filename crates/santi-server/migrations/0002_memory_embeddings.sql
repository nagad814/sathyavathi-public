-- D69: optional semantic recall. A unit-normalized embedding of the memory text, filled in by
-- the configured embedding provider (or by dreaming); null when no provider is configured or
-- the memory predates it. Word search stays the fallback and needs no extension.
ALTER TABLE memory ADD COLUMN embedding real[];
