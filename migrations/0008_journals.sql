CREATE TABLE journals (
 scope TEXT NOT NULL, id TEXT NOT NULL, document TEXT NOT NULL, item INTEGER NOT NULL,
 author TEXT NOT NULL, created INTEGER NOT NULL DEFAULT(unixepoch()),
 payload TEXT NOT NULL, fingerprint TEXT NOT NULL,
 state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending','approved','rejected')),
 reviewer TEXT, decided INTEGER, note TEXT, PRIMARY KEY(scope,id),
 FOREIGN KEY(scope,document) REFERENCES documents(scope,id),
 FOREIGN KEY(scope,author) REFERENCES membership,
 FOREIGN KEY(scope,reviewer) REFERENCES membership,
 CHECK(author!=reviewer)
);
CREATE UNIQUE INDEX active_journal ON journals(scope,document,item) WHERE state!='rejected';
CREATE TRIGGER lock_journal BEFORE UPDATE ON journals
WHEN OLD.state!='pending' OR NEW.state='pending' OR NEW.payload!=OLD.payload
 OR NEW.fingerprint!=OLD.fingerprint OR NEW.author!=OLD.author
 OR NEW.document!=OLD.document OR NEW.item!=OLD.item OR NEW.scope!=OLD.scope
 OR NEW.id!=OLD.id OR NEW.created!=OLD.created OR NEW.reviewer IS NULL OR NEW.decided IS NULL
BEGIN SELECT RAISE(ABORT,'invalid journal transition'); END;
