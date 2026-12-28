# AccoTech Agentic System

**Planning stage · [Master plan v1.3](MASTER_PLAN.md)**

AccoTech aims to help finance teams review records across different ERP systems, trace each result to its source and approve specific changes. The first milestone is an offline bank reconciliation statement (BRS) for one company and one period.

> આ પ્રોજેક્ટ હમણાં આયોજનના તબક્કામાં છે. પ્રથમ આવૃત્તિ બેંક સ્ટેટમેન્ટ અને ખાતાવહીની સરખામણી કરશે. જે વ્યવહારોનો મેળ ન થાય તેની યાદી અને મૂળ પુરાવા ચકાસણી માટે બતાવશે.

## Agentic system architecture

A finance professional gives the system a goal, such as “Check April purchases for Company A and show me which bills need review.” The **master agent (A00)** turns that goal into tasks, selects specialists and tracks the evidence they return. The **Rust runtime** owns the run, saves progress and enforces permissions. Only the human owner can authorize a change within their scope.

> તમે કંપની, સમયગાળો અને કામ નક્કી કરો છો. મુખ્ય એજન્ટ કામ વહેંચે છે. નિષ્ણાતો પુરાવા સાથે પરિણામ આપે છે. સ્વતંત્ર ચકાસણીમાં ભૂલ મળે તો કામ સુધારા માટે પાછું જાય છે. તમારા અહેવાલ માટે ખાતાવહીમાં ફેરફાર કરવાની જરૂર નથી.

```mermaid
flowchart TD
    U["Human owner · goal, company and period"] --> M["A00 · plan and track tasks"]
    M --> T["Selected teams and specialists"]
    M --> B["A13 · recall approved client context"]
    B --> T
    T --> G["Policy gateway · MCP, files and APIs"]
    G --> D["Source records and draft results"]
    D --> V{"A09 · independent checks pass?"}
    V -->|No| E["Review exceptions and correct inputs"]
    E --> M
    V -->|Yes| H{"Requested outcome"}
    H -->|Report only| R["A12 · report and evidence"]
    H -->|Change| A{"Human approves exact draft?"}
    A -->|No| S["Stop without writing"]
    A -->|Yes| W["Gateway executes and reads back"]
    W -->|Confirmed| R
    W -->|Uncertain| E
```

### Who does the work?

The [role catalogue](MASTER_PLAN.md#41-agent-catalogue) defines **301 roles** across one runtime. A run activates only the roles it needs. A role can use a tested calculation, a model or both.

| Layer | Responsibility |
| --- | --- |
| Human owner | Set permissions, resolve material exceptions and approve individual changes. |
| A00 master agent | Split the goal into tasks, manage dependencies and assemble evidence. A00 cannot override a failed check. |
| A01–A16 teams | Twelve professional departments and four technical teams coordinate specialist work. A05 alone has 12 costing leads with 10 specialists each. |
| Specialists | Apply versioned procedures to scoped inputs. Return a result, source references and unresolved questions. |

### Example · reviewing purchases

For the April review, **A01** extracts documents, **A02** checks invoices and **A04** matches them to receipts. If an invoice lists 100 units and the receipt shows 90, the team flags 10 units for review. **A09** independently checks the quantities and source references. **A12** can report the verified discrepancy without changing the ledger. If a correction is requested, **A03** prepares a separate draft for verification and approval.

### Where data and permissions live

- **Workspace and runtime** — The proposed Tauri and React desktop app sends goals to the Rust controller. DSH, OpenClaw and Hermes are optional adapters for coordination, messaging and delegated work. The controller retains authority over every run.
- **Records and memory** — SQLite stores local task state, approvals and audit history. DuckDB analyses scoped snapshots. A13 retrieves approved experience for the current client through Hindsight. The original accounting records remain authoritative.
- **Tools and calculations** — The gateway checks each requested action against the user's permissions. Models can suggest classifications. Deterministic code computes amounts and totals. The first offline workflow must work with models disabled.

See [architecture and proposed stack](MASTER_PLAN.md#3-architecture-and-proposed-stack) for implementation details.

## Start here

Read [the development plan](MASTER_PLAN.md) for the architecture, role IDs, connector register and delivery sequence. There is no runnable release or live ERP connection to configure yet. Reviewing the plan requires no API keys.

### First acceptance test

Use synthetic records for one company and month. A bank statement shows a ₹10,000 deposit and a ₹250 fee. The ledger contains only the deposit with the same transaction reference.

1. Match the deposit once and show both source rows.
2. Flag the ₹250 fee as missing from the ledger. Leave the ledger unchanged.
3. Export the BRS, discrepancy report and evidence index. Repeat offline with model access disabled and verify identical totals and matches.
4. Repeat with a second company using the same reference. Verify that its records never appear in the first company's results.

## Proposed multi-ERP expansion

The following targets extend the integration ideas in section 8. They are candidates for testing. The existing Tally connector retains ID C06. Each client keeps its own ERP as the system of record.

| Target | Connection to evaluate | First read-only test |
| --- | --- | --- |
| Zoho Books | MCP or Books API | Compare unpaid invoices with the receivables report |
| Frappe / ERPNext | Frappe MCP or REST API | Trace a purchase order to receipts and supplier invoices |
| TallyPrime | Local XML or ODBC adapter behind the gateway | Compare ledger balances with voucher totals |
| OpenTally | Versioned adapter | Validate a sample voucher export against the shared format |
| Odoo | MCP or external API | Compare stock movements with recorded balances |
| QuickBooks Online | MCP or Accounting API for eligible accounts | Reproduce an invoice ageing report |

Check supported versions, account eligibility, permissions and sandbox access before enabling a connector. Test each operation independently. Keep unsupported operations disabled.

## Beyond reconciliation

- **Sales and purchasing** — trace orders, invoices, receipts and outstanding balances.
- **Inventory and costing** — review stock movements, allocate costs and explain variances. See the [A05 specialist teams](MASTER_PLAN.md#a05-catalogue) and [cost workflows](MASTER_PLAN.md#cost-workflows).
- **Payroll, tax and compliance** — validate inputs and prepare drafts under verified rules for the relevant jurisdiction and period.
- **Audit and management reporting** — connect exceptions, budgets and forecasts to source evidence using the [financial ontology](MASTER_PLAN.md#ontology).

## Implementation safeguards

Start with the Rust workspace, SQLite storage, client isolation tests and audit records in section 11. Use fixed-point arithmetic for financial totals. AI may suggest classifications and explain discrepancies. An independent check must verify the figures.

Default to read-only access. For a proposed write, show the company, period, evidence and exact change. Require approval for that action, verify the result in the ERP and record the outcome. Bank transfers and salary disbursements are outside scope.

Use synthetic data in this public repository, including issues and test fixtures. Keep client files, credentials, database copies and production logs private.
