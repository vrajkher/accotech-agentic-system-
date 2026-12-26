CREATE TABLE model_usage(
 scope TEXT NOT NULL, run TEXT NOT NULL, actor TEXT NOT NULL,
 provider TEXT NOT NULL, model TEXT NOT NULL, status TEXT NOT NULL,
 tokens INTEGER NOT NULL, micro_usd INTEGER NOT NULL, created INTEGER NOT NULL DEFAULT(unixepoch()),
 PRIMARY KEY(scope,run), FOREIGN KEY(scope,actor) REFERENCES membership
);
CREATE INDEX model_window ON model_usage(scope,created);
