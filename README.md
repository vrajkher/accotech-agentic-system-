# AccoTech Agentic System

See [Sprint 4](docs/sprint4.md) for purchase and sales journals, GST checks and the example CSV.

See [Sprint 3](docs/sprint3.md) for document imports, OCR setup and graph review.

See [Sprint 2](docs/sprint2.md) for optional OpenClaw, Hermes and Hindsight setup.

See the [Sprint 1 task runner](docs/sprint1.md) for goal planning, verification and optional provider setup.

Local development build covering parts of phases 1–3 and 5–8 of [Master Plan v1.3](MASTER_PLAN.md).
Use synthetic records only. The first release here exercises the infrastructure.
Bank reconciliation is excluded. See the [phase tracker](docs/delivery.md) for available workflows and remaining work.

## Run locally

Use Node 24 with npm and stable Rust with Cargo, rustfmt and Clippy. A C compiler builds bundled SQLite.
Python 3.12 is needed for document imports, the graph, package tools and black-box tests.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
(cd apps/dashboard && npm ci && npm run build)
cargo build --locked
umask 077
mkdir -p private
export ACCOTECH_DB="$PWD/private/local.db"
target/debug/accotech provision synthetic one 2026-03 INR > private/credentials.json
target/debug/accotech serve
```

Provision once per client, company and month. Save the three returned
`[scope, role, bearer_token]` triples privately. Provisioning is a trusted
local administrator operation. Give each identity to its designated user.
Only token digests are stored. Use separate operator and reviewer identities.
The service binds to 127.0.0.1 on port 7331. The public routes serve the dashboard and health check. API records require authentication. Open http://127.0.0.1:7331 and load the local credentials file for synthetic testing.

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
python -m pip install playwright
python -m playwright install chromium
python tests/ui.py
cargo test retrieval_benchmark_v1 -- --nocapture
```

The last command measures deterministic SQLite lookup on 50 revised synthetic
facts and 50 unrelated-company queries. It does not measure semantic search.
