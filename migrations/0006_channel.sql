CREATE TABLE channel_bindings(
 id TEXT PRIMARY KEY, scope TEXT NOT NULL, actor TEXT NOT NULL,
 route TEXT NOT NULL, token_hash TEXT UNIQUE NOT NULL, refs TEXT NOT NULL,
 enabled INTEGER NOT NULL DEFAULT 1,
 FOREIGN KEY(scope,actor) REFERENCES membership
);
CREATE UNIQUE INDEX single_channel_route ON channel_bindings(route) WHERE enabled=1;
CREATE TABLE channel_work(
 id TEXT PRIMARY KEY, binding TEXT NOT NULL REFERENCES channel_bindings,
 event_key TEXT UNIQUE NOT NULL, intent TEXT NOT NULL, state TEXT NOT NULL,
 created INTEGER NOT NULL DEFAULT(unixepoch()),expires INTEGER NOT NULL,
 snapshot TEXT, fingerprint TEXT, reviewer TEXT, decided INTEGER, receipt TEXT,
 CHECK(state IN ('queued','preparing','blocked','review','approved','rejected','handed_off'))
);
CREATE INDEX channel_inbox ON channel_work(binding,created);
