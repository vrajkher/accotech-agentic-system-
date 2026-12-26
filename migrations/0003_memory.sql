CREATE TABLE facts(
 scope TEXT, key TEXT, revision INTEGER, kind TEXT NOT NULL, summary TEXT,
 source TEXT NOT NULL, author TEXT NOT NULL, reviewer TEXT, expires INTEGER NOT NULL,
 exportable INTEGER NOT NULL DEFAULT 0, state TEXT NOT NULL, PRIMARY KEY(scope,key,revision),
 FOREIGN KEY(scope,author) REFERENCES membership, FOREIGN KEY(scope,reviewer) REFERENCES membership,
 CHECK(author != reviewer)
);
CREATE UNIQUE INDEX active_fact ON facts(scope,key) WHERE state='approved';
CREATE TABLE outbox(
 seq INTEGER PRIMARY KEY, scope TEXT, key TEXT, revision INTEGER, operation TEXT,
 UNIQUE(scope,key,revision,operation), FOREIGN KEY(scope,key,revision) REFERENCES facts
);
CREATE TABLE transient(
 scope TEXT, actor TEXT, kind TEXT, session TEXT, value TEXT, expires INTEGER,
 PRIMARY KEY(scope,actor,kind,session), FOREIGN KEY(scope,actor) REFERENCES membership
);
CREATE TRIGGER finish_work AFTER UPDATE OF state ON jobs
 WHEN NOT EXISTS(SELECT 1 FROM jobs WHERE scope=NEW.scope AND run=NEW.run AND state IN ('queued','running'))
 BEGIN DELETE FROM transient WHERE scope=NEW.scope AND kind='M01' AND session=NEW.run; END;
