# Sprint 1 · Read-only agent runtime

Use synthetic data. In the dashboard sign in as an operator, open Task runner,
select source rows, enter a short goal and click Preview plan. Inspect the
route, agents and dependencies before Submit and run. Expand a task to see its
source references and findings. The ID lets you check status or resume later.

| Example goal | Plan |
|---|---|
| Index these sources | A01 delegates collection and validation to A01.01 and A01.07 |
| Summarize ledger totals | A01 → A03 → A09 → A12 |
| Check for reused sources and zero amounts | A01 → A03 and A08 → A09 → A12 |

The offline classifier recognizes English keywords and the Gujarati terms
સંદર્ભ, સરવાળો and જોખમ. Use 1–250 distinct references. The source selection
defines the population. Equal source labels and zero amounts are review
candidates. No liability, fraud or balance-sheet conclusion follows. A09
independently checks the signed totals and candidates against the scoped rows.
A12 emits a read-only summary. No approval, filing or posting can be requested
through this route. Bank reconciliation is excluded.

## HTTP

POST /v1/plan/goal with the usual operator headers and a body like

```json
{"run_id":"check-001","goal":"Check for exceptions","input_refs":["B-001"],"provider":"offline","consent":false}
```

B-001 must already exist. The response has intent, route, tasks and optional
usage. Submit the tasks array to POST /v1/runs and start with POST
/v1/runs/check-001/resume. A00 rejects modified analysis graphs. Results
include provisional specialist evidence, an A09 verification step and the
final report. A failed check blocks downstream work. The server scans every
15 seconds for interrupted runs after leases expire. It only recovers runs
with a prior claim and valid operator membership. Cancellation and retry
budgets remain in force. An unstarted queue still requires explicit resume.

## Optional classifiers

GET /v1/providers lists configured options, without testing connectivity.
Offline rules always work without credentials. All other options use an
OpenAI-compatible chat completions interface with a 64-token output cap.
Choose a model that can return one classification word within that limit.
Set service environment variables before launch and keep secrets out of Git.

| Provider | Required settings |
|---|---|
| local | ACCOTECH_LOCAL_MODEL and ACCOTECH_LOCAL_PORT on trusted IPv4 loopback |
| openai | ACCOTECH_OPENAI_MODEL, OPENAI_API_KEY, ACCOTECH_OPENAI_MICRO_USD_PER_1K |
| deepseek | ACCOTECH_DEEPSEEK_MODEL, DEEPSEEK_API_KEY, ACCOTECH_DEEPSEEK_MICRO_USD_PER_1K |

The operator explicitly selects a provider. Remote choices require consent
for each preview plus a positive ACCOTECH_DAILY_MICRO_USD service setting.
Only the typed goal, classification instructions, model and output limit go
in the request. No automatic ledger, identity or memory context is included.
Never type sensitive data into the goal. A provider error or malformed response
can fall back to offline keywords. An explicit unsupported decision, missing
configuration or denied budget stops the request. There is no provider-to-provider
failover or automatic retry of a potentially billable call.

GET /v1/model-usage exposes the 100 most recent calls in this workspace.
A reservation consumes the run ID even on failure. Use New run to change the
request. Each scope has a rolling 24-hour budget of ACCOTECH_DAILY_TOKENS
(default 8192) and ACCOTECH_DAILY_MICRO_USD (default 0). The broker reserves
1024 tokens before dispatch and settles against reported total tokens. Unknown
usage retains the reservation. The configured integer rate is micro-US dollars
per thousand tokens. Use a conservative upper rate for the model. Costs are
estimates, not invoices. Set hard billing limits with the provider.

Automated tests use a loopback stub, offline plans and synthetic ledger entries.
Live provider accounts, model quality and billing remain unverified. The
301-role catalogue includes definitions without executable handlers.
