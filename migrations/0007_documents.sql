CREATE TABLE documents(
 scope TEXT NOT NULL, id TEXT NOT NULL, author TEXT NOT NULL, filename TEXT NOT NULL,
 original BLOB NOT NULL, extraction TEXT NOT NULL, graph TEXT NOT NULL,
 fingerprint TEXT NOT NULL, created INTEGER NOT NULL DEFAULT(unixepoch()),
 state TEXT NOT NULL CHECK(state IN ('pending','blocked','approved','rejected')),
 reviewer TEXT, decided INTEGER, note TEXT, PRIMARY KEY(scope,id),
 FOREIGN KEY(scope,author) REFERENCES membership,
 FOREIGN KEY(scope,reviewer) REFERENCES membership,
 CHECK(author!=reviewer)
);
CREATE TABLE document_keys(
 scope TEXT NOT NULL, business TEXT NOT NULL, id TEXT NOT NULL,
 PRIMARY KEY(scope,business),FOREIGN KEY(scope,id) REFERENCES documents
);
CREATE TRIGGER protect_document BEFORE UPDATE ON documents
WHEN OLD.state NOT IN ('pending','blocked')
BEGIN SELECT RAISE(ABORT,'closed document'); END;
