# Sprint 2 · Reviewed channel replies

Use synthetic data exclusively. No actual account or channel is enabled by
installation. Run the backend and dashboard as in the README. All integrations
are optional. Direct desktop requests still work offline.

## Bind an OpenClaw command

Use a dedicated, trusted OpenClaw gateway profile for one synthetic workspace.
Disable competing listeners, transcript learning and other memory writers.
This plugin uses the registered command API. It never provides a tool to an LLM.
The server and gateway must share a loopback network namespace.

1. Sign in as the operator of a client named `synthetic`. Add synthetic ledger
   row B-001. Copy integrations/openclaw/route.example.json to the ignored
   private directory. Replace its route with the exact authorized command
   context. Map channel, accountId, senderId, sessionKey and messageThreadId
   to channel, account, sender, conversation and thread. Use "root" if the
   platform has no thread. Use only session keys unique to one conversation.
   Never bind a shared, ambiguous or catch-all session. Select 1–250 existing
   references. No chat instruction can expand this selection.
2. With the operator's ACCOTECH_SCOPE, ACCOTECH_TOKEN and the server's
   ACCOTECH_DB set locally, run the following in a private shell.

```sh
umask 077
target/debug/accotech bind-channel private/route.json > private/binding.json
```

3. In a separate environment with no AccoTech user credentials, set
   ACCOTECH_CHANNEL_TOKEN to the returned token. Load the plugin directory
   integrations/openclaw into the dedicated gateway and allow only the reviewed
   plugin ID accotech-channel. Protect its environment from other plugins.
4. An authorized sender can submit `/accotech risk request-001` or
   `/accotech summary request-002`. Use one unique request ID per channel
   and account. The command API supplies no stable message ID, so the final
   argument is the idempotency key. The handler suppresses unapproved replies.
5. Refresh **Channel replies** in the AccoTech dashboard. Inspect the
   destination, exact text, evidence and helper status as a separate reviewer.
   Approve or reject within one hour. A changed fingerprint is rejected.
6. The same sender can collect the approved text once with
   `/accotech collect request-001`. The database atomically consumes approval
   before releasing text. A handoff receipt confirms release to the plugin.
   It cannot prove delivery by an external platform. Investigate ambiguous
   delivery manually. Never replay an uncertain send.
7. In the operator environment run `target/debug/accotech unbind-channel ID`
   using the returned binding ID to disable pending and future collection.
   Rebinding requires a new secret. Keep old evidence for audit.

GET /v1/channel-reviews lists the current scope's work. POST to the same
endpoint with id, fingerprint and approve records the review. POST /v1/openclaw
takes a binding bearer token and a JSON route, event and action. Global event
deduplication uses channel, account and event. An interrupted external call
does not restart automatically. A preparing item expires and requires manual
inspection before a fresh request. A09 checks the selected ledger totals and
exception evidence before draft preparation. No financial write is available.

## Optional Hermes specialist

Use a dedicated isolated Hermes API server with a local model. Disable tools,
MCP servers, secondary listeners, schedules, persistent transcript learning,
automatic skill changes and direct sends. The toolset listing cannot attest
to the entire machine or unlisted extensions. Leave this adapter disabled if
the profile cannot be isolated. Set API_SERVER_KEY in that service. On the
AccoTech server set ACCOTECH_HERMES=isolated, HERMES_PORT and HERMES_API_KEY
to the corresponding loopback port and credential.

The worker checks GET /v1/toolsets before each call. Any enabled toolset or
unrecognized listing blocks the request. It calls POST /v1/chat/completions
once per run, with an isolated session, synthetic totals, currency, flagged
row count and count of applicable approved memories. It accepts only the
expected review focus with matching run and evidence digest. Rust constructs
the outgoing text. Invalid, unavailable or stale answers block release.
Hermes never receives a ledger credential, channel destination or message text.

## Optional Hindsight service

The Docker Compose stack targets Linux amd64 with persistent PostgreSQL and
Ollama volumes. Review image sources, model licenses and host resources first.
The compressed Hindsight and Ollama layers alone total about 5.56 GB. Allow
additional disk for extracted images, models, embeddings, indexes and backups.
Install Docker Compose v2. In integrations/hindsight set HINDSIGHT_MODEL to a
reviewed Ollama model tag and HINDSIGHT_TOKEN to a private random 64-character
hexadecimal secret. Set HINDSIGHT_PORT to 8888 or another free local port.

```sh
docker compose config --quiet
docker compose up -d ollama
docker compose exec ollama ollama pull "$HINDSIGHT_MODEL"
docker compose up -d hindsight gateway
docker compose ps
```

Only the token-checking proxy is published to loopback. Protect its Docker
network and volumes. Do not expose the raw API. Configure ACCOTECH_HINDSIGHT=local,
HINDSIGHT_TOKEN and HINDSIGHT_PORT on the AccoTech server. Ensure the tenant's
opaque scope bank is provisioned. Use the reviewer sync-one command documented
in foundation.md for approved index updates. Recall accepts document IDs as
ranking hints only. SQLite rechecks scope, expiry, approval, export eligibility
and revision. Failure uses scoped local lookup and marks the channel draft
degraded. Disable the flag and restart to revert to local-only lookup.
Use docker compose down to stop the stack without deleting its volumes.

## Controlled learning and verification

After handoff an operator may propose a one-day M08 correction. The source is
the ticket ID and the key is ledger- followed by the ticket ID. A separate
reviewer opens Memory, enters the key, inspects Revisions and approves or
revokes the proposal. The ordinary memory export restrictions apply. No raw
chat transcript is copied and no automatic policy or posting is learned.

The integration suite executes the plugin handler against a real temporary
AccoTech server with synthetic OpenClaw context and simulated loopback Hermes
and Hindsight services. External delivery, live model responses and full
self-hosted retrieval benchmarks need separate qualification. Reference
contracts were inspected at OpenClaw 0afc1c84, Hermes a6009954 and Hindsight
fc7ea87f. Pin and retest each deployment before enabling an adapter.

OpenClaw CLI 2026.12.21 with Node 24.24.0 loaded this plugin and registered
the accotech command in an isolated development profile. To repeat that check
in a fresh test profile after reviewing the local source, use

```sh
openclaw plugins lint --root "$PWD/integrations/openclaw" --json
openclaw plugins install --link --force --accept-capabilities "$PWD/integrations/openclaw"
openclaw plugins inspect accotech-channel --runtime --json
```

The last command should report status loaded and command accotech. The plugin
link refers to the working directory, so avoid changing that source while a
gateway is active. No messaging account is needed for this check.
