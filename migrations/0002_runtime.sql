CREATE TABLE runs(
 scope TEXT NOT NULL, run TEXT NOT NULL, actor TEXT NOT NULL, fingerprint TEXT NOT NULL,
 expires INTEGER NOT NULL, PRIMARY KEY(scope,run), FOREIGN KEY(scope,actor) REFERENCES membership
);
CREATE TABLE jobs(
 scope TEXT, run TEXT, task TEXT, envelope TEXT NOT NULL, state TEXT DEFAULT 'queued',
 attempts INTEGER DEFAULT 0, max_attempts INTEGER NOT NULL, lease TEXT, until_time INTEGER,
 result TEXT, PRIMARY KEY(scope,run,task), FOREIGN KEY(scope,run) REFERENCES runs
);
CREATE TABLE dependencies(
 scope TEXT, run TEXT, task TEXT, parent TEXT, PRIMARY KEY(scope,run,task,parent),
 FOREIGN KEY(scope,run,task) REFERENCES jobs, FOREIGN KEY(scope,run,parent) REFERENCES jobs
);
