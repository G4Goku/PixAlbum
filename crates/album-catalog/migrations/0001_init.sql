-- PixAlbum catalog, schema version 1.
-- Times are integer milliseconds. `captured_ms` is the camera clock as written in EXIF
-- (local time, no zone, stored as if it were UTC); `taken_ms` adds the camera's sync offset
-- and is what the app sorts and filters by.

CREATE TABLE meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
) STRICT;

CREATE TABLE folders (
  id   INTEGER PRIMARY KEY,
  path TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE cameras (
  key       TEXT PRIMARY KEY,          -- make|model|serial
  make      TEXT,
  model     TEXT,
  serial    TEXT,
  offset_ms INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE photos (
  id            INTEGER PRIMARY KEY,
  folder_id     INTEGER NOT NULL REFERENCES folders(id),
  name          TEXT NOT NULL,
  size          INTEGER NOT NULL,
  mtime_ms      INTEGER NOT NULL,
  fp            TEXT NOT NULL UNIQUE,  -- fingerprint: duplicates are skipped at import
  format        TEXT NOT NULL,         -- jpeg | png | tiff | webp
  width         INTEGER NOT NULL DEFAULT 0,  -- as stored, before orientation
  height        INTEGER NOT NULL DEFAULT 0,
  orientation   INTEGER NOT NULL DEFAULT 1,  -- EXIF 1..8
  captured_ms   INTEGER,
  taken_ms      INTEGER,
  cam_key       TEXT REFERENCES cameras(key),
  lens          TEXT,
  iso           INTEGER,
  shutter       TEXT,                  -- as shown to people, e.g. "1/250"
  aperture      REAL,
  focal         REAL,
  rating        INTEGER NOT NULL DEFAULT 0 CHECK (rating BETWEEN 0 AND 5),
  label         TEXT CHECK (label IN ('red', 'yellow', 'green', 'blue', 'purple')),
  flag          INTEGER NOT NULL DEFAULT 0 CHECK (flag IN (-1, 0, 1)),  -- -1 reject, 1 pick
  preview_state INTEGER NOT NULL DEFAULT 0,  -- 0 none, 1 embedded thumb, 2 thumb, 3 preview
  missing       INTEGER NOT NULL DEFAULT 0,
  imported_ms   INTEGER NOT NULL,
  UNIQUE (folder_id, name)
) STRICT;

CREATE INDEX photos_taken ON photos (taken_ms);
CREATE INDEX photos_rating ON photos (rating);
CREATE INDEX photos_flag ON photos (flag);
CREATE INDEX photos_preview ON photos (preview_state) WHERE preview_state < 3;

CREATE TABLE keywords (
  id   INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE
) STRICT;

CREATE TABLE photo_keywords (
  photo_id   INTEGER NOT NULL REFERENCES photos(id) ON DELETE CASCADE,
  keyword_id INTEGER NOT NULL REFERENCES keywords(id) ON DELETE CASCADE,
  PRIMARY KEY (photo_id, keyword_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE jobs (
  id          INTEGER PRIMARY KEY,
  kind        TEXT NOT NULL,
  state       TEXT NOT NULL,           -- queued | running | done | failed | cancelled
  payload     TEXT,
  done        INTEGER NOT NULL DEFAULT 0,
  total       INTEGER NOT NULL DEFAULT 0,
  summary     TEXT,
  created_ms  INTEGER NOT NULL,
  finished_ms INTEGER
) STRICT;
