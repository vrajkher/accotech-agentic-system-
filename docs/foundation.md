# Foundation contracts and delivery status
See [the delivery tracker](delivery.md) for subsequent builds. The following describes the original foundation milestone.

The original master plan remains the reference catalogue. This branch follows
the owner's revised sequence. Complete foundation, runtime and memory checks
before business workflows. Skip Phase 4 throughout. Retain shared file, ledger
and evidence interfaces. Future phases 5–8 use a separately selected non-bank
scenario. An excluded feature cannot count as a passed test.

## What runs

| Area | Available | Limits |
|---|---|---|
| 1. Storage | Versioned SQLx migrations, scoped profiles, append-only audit, fixed decimal ledger references and trusted-root file reader | No postings or live data. A local database administrator is trusted. |
| 2. Orchestration | 301 definitions including 29 leads, typed A00 planning, parent and dependency checks, queue, leases, cancellation and evidence | Only source reference inspection is executable. No model or worker credentials are needed. |
| 3. Learning | M01–M12 policies, reviewed revisions, local recall, opt-in Hindsight transport, package verification and graph projection | External service benchmarks, live model tests and production hardening remain open. |

Core services are modules in one Rust library with private database access.
The Axum binary consumes this library. The catalogue generator reads the 1.3
tables and fails on unexpected counts. Role IDs confer no authority.
The coverage register lists all F01–F60 and C01–C20 design targets.
C08 is excluded. Bank-specific children A04.01 and A04.12 remain historical
definitions only. All professional capabilities are deferred.
Provider, OpenClaw, Hermes and verification traits are in the adapters module.
The DSH-style lifecycle runs locally. No external worker or plugin runs by default.

## HTTP interface

Send JSON with Content-Type application/json, X-Scope and a bearer token.
Every scope selects one client, company and period. Use opaque run IDs safe for
a URL path. A changed scope requires a credential authorized for that scope.

| Method and route | Request and result |
|---|---|
| GET /v1/profile | Profile and immutable ledger rows [reference, amount, source] |
| GET /v1/audit | Events [sequence, actor, action, evidence, epoch seconds] |
| GET /v1/roles | Version and catalogue |
| POST /v1/ledger | Operator supplies string fields reference, amount, currency and source. Currency must match the profile. |
| POST /v1/plan/index | Operator sends run_id and input_refs. Returns an A00 plan for inspection, collection in batches of 16 and validation. |
| POST /v1/runs | Operator submits a complete task array. Identical replay returns created=false. Changed content under an existing run ID conflicts. |
| GET /v1/runs/{run} | Rows [task ID, state, attempt count, serialized evidence or null] |
| POST /v1/runs/{run}/resume | Operator dispatches eligible work and retrieves status. Repeat after restart or lease expiry. |
| DELETE /v1/runs/{run} | Operator cancels unfinished tasks and invalidates leases. |
| POST /v1/memory | Tagged requests described below. |

The sample envelope in examples/tasks.json requires reference X in the synthetic
profile. Plans are limited to 64 tasks, 3,000 reference uses, three attempts per
task, four active leases per scope, 30 seconds per lease and one hour per run.
Workers can repeat read-only work after a crash. Lease fencing permits one
committed result. Independent reference checks cover structure and provenance,
not financial correctness. Start is explicit. Sprint 1 adds automatic recovery for previously claimed tasks.

## Memory and skills

M01 is tied to an active run and cleared on terminal state. M02 is private to
an actor and session with a maximum 24-hour lifetime. Both are library methods.
M03–M12 use versioned records. M07 and M10 stay local. Organization knowledge
stays scoped until a separate sharing policy exists. Recall and reflect are
available to the operator and reviewer. A reflection is an advisory extract.

Example request bodies, in sequence, for separate operator and reviewer sessions:

```json
{"action":"propose","draft":{"key":"mapping","kind":"M08","summary":"SYNTHETIC Packaging","source":"fixture/1","ttl_seconds":3600}}
{"action":"revisions","key":"mapping"}
{"action":"approve","key":"mapping","revision":1}
{"action":"recall","query":"mapping"}
{"action":"reflect","query":"mapping"}
{"action":"revoke","key":"mapping","revision":1,"erase":true}
{"action":"expire"}
```

Only the operator proposes. Only the reviewer can inspect history, approve
the newest unexpired draft, revoke or purge a summary, and sweep expired
entries. Source IDs and audit evidence survive summary erasure. Expired facts
are withheld on reads even before sweeping. A correction uses a new revision.
The Python skill registry validates local trusted package files, schemas,
permissions and examples. It binds the content digest to an approved M05
revision. To roll back, propose and independently approve the previous package
as a new revision. The tests exercise v1 to v2 to v1. Only the built-in source
index handler can execute. Packages never supply executable code.

### Optional Hindsight

HTTP memory reads default to SQLite. Sprint 2 adds opt-in broker recall. The Rust broker accepts an optional Hindsight
client for ranked document IDs and filters all results against local approvals.
The local adapter targets /v1/default/banks on a dedicated loopback service.
Provision the matching opaque scope bank with local models first. To send one
queued update, set ACCOTECH_DB, ACCOTECH_SCOPE, ACCOTECH_TOKEN (reviewer),
HINDSIGHT_PORT and HINDSIGHT_TOKEN, then run `target/debug/accotech sync-one`.
Only reviewed synthetic alphabetic labels beginning with "SYNTHETIC " are
eligible. No raw ledger rows, sources or credentials are included in summaries.
An unsuccessful sync preserves the outbox item. Inspect uncertain outcomes
before retrying. Only synthetic mock requests have been tested. Keep live
sync disabled pending retrieval, memory, latency, cost and deletion benchmarks.

### Graph

Run `python ontology/project.py` with scoped credentials and a running server.
It rebuilds an in-memory Oxigraph projection from one authorized snapshot,
checks SHACL constraints with pySHACL and queries source links using SPARQL.
Imported rows are proposed. The versioned OWL vocabulary references FIBO
Party and Contract IRIs only. Verify and pin an upstream FIBO release and
license before importing or distributing third-party ontology files.

## Migration and operational boundaries

Start with a new private database. Startup applies numbered migrations in
order. Back up the stopped database before upgrades and restore it together
with the matching binary on rollback. SQLite storage is not encrypted by the
application. Protect the host, directory and local administrator account.
Use a trusted read-only file root. Never enable remote access to the HTTP port.
No account rotation UI, production identity provider, regulatory rule packs,
official approvals, live connectors or Windows distribution are included.
