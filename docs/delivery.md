# AccoTech delivery tracker

The development build is for synthetic records only. Production readiness
requires evidence for all applicable master plan gates. The bank reconciliation
milestone and matching functionality remain excluded.

| Phase | Delivered in the branch | Still open |
|---|---|---|
| 1 | Local profiles, identities, scoped SQL, decimal rows, append-only audit | Production identity management and host hardening |
| 2 | 301 definitions, bounded reference indexing, goal classification, ledger totals and exception checks, lease recovery | Broader agent handlers and external worker qualification |
| 3 | Versioned corrections, skill packages, local memory, synthetic Hindsight transport tests, [approved document graphs and SHACL](sprint3.md) | Live recall and resource benchmarks, complete scoped ontology |
| 4 | Excluded | None in this build |
| 5 | [15 worksheets and BOM calculations](phase5.md), [invoice journals](sprint4.md) | Remaining capabilities in schemas/coverage.json, jurisdiction packs, 18 costing methods and 36-step official close |
| 6 | Reviewed channel handoff, two-identity local review, correction history, exact approval and receipt | Staff routing, communications and live action confirmation |
| 7 | Twelve web sections with English and Gujarati navigation, mobile layout and approved JSON reports | Complete translation, additional control and cost views, native Tauri shell |
| 8 | CI, 250-client test, stop/copy/restore, browser walkthrough and Windows packaging job | Production connector, failure and release qualification, signing |

## Walkthrough

1. Follow the README. In a synthetic test environment load the credentials file
   and select Operator. In normal use distribute only the individual's triple.
2. In Source ledger add reference B-001, amount 2000 and source plant/1.
3. Open Worksheets, leave Production cost selected, choose B-001, check the
   default inputs and request review. Expect completed cost 2000 and unit cost 20.
4. Sign out and use the separate Reviewer credential. Open the pending item.
   Check inputs, source, period and calculation. Return it with a reason or
   approve local release. Approvals expire if undecided for 24 hours.
5. In Reports select the approved item and export JSON. The receipt identifies
   the local decision only. No external action or financial posting occurs.

POST /v1/reviews takes sheet and optional prior ticket. GET /v1/reviews lists
scoped evidence and decisions. POST /v1/decisions takes ticket, fingerprint,
approve and note. Approval recomputes the snapshot with the same rules and
rejects changed data. This is a consistency check, not a second financial
implementation. Cross-company, stale, duplicate and unauthorized requests
are tested. A returned item keeps its evidence and accepts a linked revision.

## Release checks

Run the README tests with port 7331 free. Run cargo test scale_250_scopes
with the --nocapture test argument to see timing. This uses eight concurrent
runs against in-memory SQLite with 250 clients sharing record identifiers,
750 reference tasks and no external model calls. It tests isolation and
exactly one committed result, not production throughput.

The Windows CI job builds the dashboard and x64 executable, packages with
Inno Setup, installs into a temporary directory and checks the HTTP root.
Download the installer from a successful workflow run. Start AccoTech Local
from the Start menu. Keep the console open and use the printed URL. The
launcher provisions one synthetic scope on first use. Keep the credentials
file private. Uninstalling the app leaves local data under %LOCALAPPDATA%
in AccoTechLocal. Stop the service and back up this directory before upgrade.
Restore it with the matching binary on rollback.
