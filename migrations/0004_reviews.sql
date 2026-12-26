CREATE TABLE reviews(
 scope TEXT NOT NULL, ticket TEXT NOT NULL, author TEXT NOT NULL,
 reviewer TEXT, reference TEXT NOT NULL, kind TEXT NOT NULL, business_key TEXT NOT NULL,
 payload TEXT NOT NULL, fingerprint TEXT NOT NULL, prior TEXT,
 created INTEGER NOT NULL DEFAULT(unixepoch()), expires INTEGER NOT NULL,
 state TEXT NOT NULL DEFAULT 'pending' CHECK(state IN ('pending','approved','returned','expired')),
 note TEXT, decided INTEGER, receipt TEXT,
 PRIMARY KEY(scope,ticket), UNIQUE(scope,prior),
 FOREIGN KEY(scope,author) REFERENCES membership,
 FOREIGN KEY(scope,reviewer) REFERENCES membership,
 FOREIGN KEY(scope,reference) REFERENCES ledger,
 FOREIGN KEY(scope,prior) REFERENCES reviews,
 CHECK(author!=reviewer)
);
CREATE UNIQUE INDEX active_review ON reviews(scope,business_key) WHERE state IN ('pending','approved');
CREATE UNIQUE INDEX active_reference ON reviews(scope,reference,kind) WHERE state IN ('pending','approved');
CREATE TRIGGER immutable_review BEFORE UPDATE ON reviews WHEN OLD.state!='pending'
 BEGIN SELECT RAISE(ABORT,'closed decision'); END;
CREATE TRIGGER keep_review BEFORE DELETE ON reviews BEGIN SELECT RAISE(ABORT,'retained evidence'); END;
