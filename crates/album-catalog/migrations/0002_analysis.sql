-- PixAlbum catalog, schema version 2: photo checks (Step 8A).
-- One row a photo whose preview has been measured. `version` is the analysis version that wrote
-- it: rows from an older one are measured again. `grp` is the id of the best photo of its burst
-- (itself for the best one) and NULL for a photo with no near-duplicate.

CREATE TABLE analysis (
  photo_id   INTEGER PRIMARY KEY REFERENCES photos(id) ON DELETE CASCADE,
  version    INTEGER NOT NULL,
  sharp      REAL NOT NULL,
  acuity     REAL NOT NULL,
  luma       REAL NOT NULL,
  shadows    REAL NOT NULL,
  highlights REAL NOT NULL,
  clip_high  REAL NOT NULL,
  clip_low   REAL NOT NULL,
  noise      REAL NOT NULL,
  hash       INTEGER NOT NULL,        -- the 64-bit difference hash, stored as signed
  score      INTEGER,                 -- 0..100, NULL until the shoot pass has run
  issues     INTEGER NOT NULL DEFAULT 0,  -- soft 1, dark 2, bright 4, noisy 8, dup 16
  grp        INTEGER
) STRICT;

CREATE INDEX analysis_score ON analysis (score);
CREATE INDEX analysis_grp ON analysis (grp) WHERE grp IS NOT NULL;
