CREATE TABLE scope(
 id TEXT PRIMARY KEY, client TEXT NOT NULL, company TEXT NOT NULL, period TEXT NOT NULL,
 currency TEXT NOT NULL, UNIQUE(client,company,period)
);
CREATE TABLE identity(id TEXT PRIMARY KEY, token_hash TEXT UNIQUE NOT NULL);
CREATE TABLE membership(
 scope TEXT REFERENCES scope, actor TEXT REFERENCES identity,
 role TEXT NOT NULL CHECK(role IN ('operator','reviewer','reader')),
 PRIMARY KEY(scope,actor)
);
CREATE TABLE ledger(
 scope TEXT REFERENCES scope, reference TEXT, amount TEXT NOT NULL, source TEXT NOT NULL,
 PRIMARY KEY(scope,reference)
);
CREATE TABLE audit(
 seq INTEGER PRIMARY KEY, scope TEXT NOT NULL, actor TEXT NOT NULL, action TEXT NOT NULL,
 evidence TEXT NOT NULL, recorded INTEGER NOT NULL DEFAULT(unixepoch()),
 FOREIGN KEY(scope,actor) REFERENCES membership
);
CREATE TRIGGER audit_immutable BEFORE UPDATE ON audit BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER audit_keep BEFORE DELETE ON audit BEGIN SELECT RAISE(ABORT,'immutable'); END;
