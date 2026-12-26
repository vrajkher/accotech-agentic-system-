# AccoTech Agentic System

Local development build for phases 1–3 of [Master Plan v1.3](MASTER_PLAN.md).
Use synthetic records only. The first release here exercises the infrastructure.
Bank reconciliation is excluded. Business workflows and the desktop UI are deferred.

## Run locally

Use stable Rust with Cargo, rustfmt and Clippy. A C compiler builds bundled SQLite.
Python 3.12 is needed for the graph, package tools and black-box tests.

```sh
cargo build --locked
umask 077
mkdir -p private
export ACCOTECH_DB="$PWD/private/local.db"
target/debug/accotech provision synthetic one 2026-03 INR
target/debug/accotech serve
```

Provision once per client, company and month. Save the three returned
`[scope, role, bearer_token]` triples privately. Provisioning is a trusted
local administrator operation. Give each identity to its designated user.
Only token digests are stored. Use separate operator and reviewer identities.
The service binds to 127.0.0.1 on port 7331. Only GET /health is public.

Set ACCOTECH_SCOPE and ACCOTECH_TOKEN in your local environment. Never commit
these values. This command checks the active profile without writing any data.

```sh
curl -fsS -H "X-Scope: $ACCOTECH_SCOPE" -H "Authorization: Bearer $ACCOTECH_TOKEN" http://127.0.0.1:7331/v1/profile
```

See [API and controls](docs/foundation.md) for task submission, memory
operations, limitations and migration guidance.

## Verify

Stop any server using port 7331. The integration suite creates its own database.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
python agents/catalogue.py
git diff --exit-code -- agents/roles.json schemas/coverage.json
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked
python -m unittest discover -s tests -v
cargo test retrieval_benchmark_v1 -- --nocapture
```

The last command measures deterministic SQLite lookup on 50 revised synthetic
facts and 50 unrelated-company queries. It does not measure semantic search.
