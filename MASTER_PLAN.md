# AccoTech Agentic System — Master Development Plan

**Version 1.3 · 26 December 2026 · Planning only**

> આ પ્રોજેક્ટમાં દરેક ગ્રાહકનું કામ અલગ રહેશે. મુખ્ય એજન્ટ કામ વહેંચશે, નિષ્ણાત ટીમો પુરાવા સાથે પરિણામ આપશે અને સ્વતંત્ર ચકાસણી પછી અધિકૃત વ્યક્તિ જરૂરી મંજૂરી આપશે. પ્રથમ કાર્યરત આવૃત્તિ બેંક અને ખાતાવહીનો મેળ કરીને તફાવતોનો અહેવાલ આપશે.

**v1.3 · Cost management and ontology.** [A05 catalogue](#a05-catalogue) · [Cost workflows](#cost-workflows) · [Ontology](#ontology) · [Delivery gates](#cost-gates). The original BRS milestone remains first.

> A05 હેઠળ 12 ટીમ અને 120 નિષ્ણાત ભૂમિકાઓ ખર્ચની ગણતરી, નિયંત્રણ અને નિર્ણયમાં મદદ કરશે. દરેક રકમનો મૂળ દસ્તાવેજ સુધીનો સંબંધ જોઈ શકાશે. કોઈપણ ખર્ચની ગણતરી અધૂરી હોય તો સિસ્ટમ કારણ બતાવીને અંતિમ મંજૂરી રોકશે.

**v1.2 · Runtime and memory decision.** DSH Super Agent supplies the work-item design and an optional repository worker. OpenClaw routes conversations. Hermes Agent executes bounded specialist tasks and drafts reusable skills. Self-hosted Hindsight is the default open-source long-term agent memory. See [runtime ownership](#31-runtime-ownership), [handoffs](#44-cross-runtime-handoffs) and [memory](#94-hindsight-memory-service).

> દરેક વિનંતી માટે અલગ કાર્ય નંબર રહેશે. OpenClaw વિનંતી પહોંચાડશે અને Hermes Agent નિર્ધારિત કામ કરશે. Hindsightમાં માત્ર મંજૂર થયેલી માહિતી જ સાચવાશે. મૂળ હિસાબ અને મંજૂરીનો રેકોર્ડ અલગ રહેશે.

## 1. Product goal and scope

Build a local-first finance workspace where a professional can give a goal, supervise several specialist teams, inspect the evidence and approve specific changes. Preserve the ability to complete standard checks offline with model access disabled. Start with one company and one period. Validate operations across 250 simulated clients before a wider rollout.

This document defines a proposed independent implementation. All features are planned. No application, credentials, live connections or performance results are included in this commit. The English specification and stable IDs support implementation. The user interface and onboarding guide will support Gujarati and English.

| Research scope | Planned deliverable | Sections |
|---|---|---|
| Part 10 – Agents and methods | 60 capabilities, role definitions and execution methods | 4–5 |
| Part 11 – Human and AI collaboration | Delegation, exceptions, approvals and verification | 6 |
| Part 12 – Client automation | Client profiles and four workflow engines | 7 |
| Part 13 – MCP | Tool gateway, local and external connectors | 8 |
| Part 14 – Skills, memory and learning | Governed skills, memory and change review | 9 |

The hierarchy follows the requested super-agent team pattern. The DSH reference is DeepSeek’s [dsh-superagent-prototype](https://github.com/deepseek-ai/dsh-superagent-prototype), a single-repository research prototype. Its work-item pattern informs A00. Production finance execution stays under the Rust harness. The role catalogue below is original project design. Proprietary SATP and Tencent internals are outside the evidence available to this project.

**First milestone.** Import a synthetic bank statement and ledger, reconcile them, explain unresolved entries and export a verified bank reconciliation statement (BRS). No live posting, payment, filing or outbound message is needed to demonstrate this milestone.

## 2. Decisions and boundaries

- Use one runtime for 301 role definitions. Activate only the roles required for a task. A role may use deterministic code, a model, or both. There is no requirement to run 301 model sessions.
- Use fixed-point decimal amounts with explicit currency, rounding rule and period. Preserve original inputs. Use deterministic code for balances, allocations and totals. Models can suggest classifications, identify missing evidence and draft explanations.
- Default to read-only tools. Show changes as drafts. Require action-specific authority for writes, filing and sending. Bank transfers and salary disbursement are outside the planned execution scope.
- Keep client data, database files, private skills, credentials and production logs out of this public repository. Use synthetic examples in code, issues and CI.
- Keep jurisdiction rules in versioned packs. Chinese process labels describe the reference workflow. Every live jurisdiction requires verified rules, effective dates, approved test cases and authorized connectors. Missing rules block the affected calculation.
- Default to local operation. Remote models, hosted storage and external connectors are opt-in. Show exactly which fields would leave the local workspace. Offline jobs needing external services remain pending.

## 3. Architecture and proposed stack

```mermaid
flowchart TD
    U[Professional workspace] --> H[A00 DSH-style work items]
    C[OpenClaw channels] --> H
    H --> P[Scoped plan and task queue]
    P --> D[Department super agents]
    D --> S[Specialists and versioned skills]
    D --> X[Hermes scoped worker]
    X --> G
    H --> M[A13 memory broker]
    D --> K[A05 cost teams]
    K --> Q[Scoped graph validation]
    Q --> F[Rust cost calculations]
    F --> V
    M --> N[Hindsight client bank]
    S --> G[Policy and MCP gateway]
    G --> R[Read and prepare tools]
    R --> V[Independent verification A09]
    V -->|Findings| E[Exception queue]
    E -->|Corrected inputs| P
    V -->|Verified draft| A[Decision and approval]
    A -->|Report only| O[Evidence and reports]
    A -->|Authorized change| W[Execute through gateway]
    W --> B[Read back and verify]
    B -->|Confirmed| O
    B -->|Uncertain| E
```

| Area | Proposed choice | Responsibility |
|---|---|---|
| Runtime | Rust workspace, Tokio, Axum | Task state, scheduling, APIs and policy |
| UI | React, TypeScript, Tauri | Windows desktop, local dashboard and live updates |
| Storage | SQLite initially, PostgreSQL for shared deployments | Durable tasks, transactions, approvals, audit and constraints |
| Analytics | DuckDB | Read-only reporting on scoped snapshots |
| Agent memory | Self-hosted Hindsight through A13 | Scoped long-term recall and synthesis of approved experience |
| Financial ontology | Selected FIBO concepts, custom RDF/OWL, Protégé | Versioned definitions and mappings |
| Relationship queries | Oxigraph and SPARQL | Rebuildable, client-scoped RDF projection from verified SQL records |
| Graph validation | Rudof and SHACL | Structural integrity checks before costing and release |
| Agent integrations | DSH Super Agent, OpenClaw, Hermes Agent | Separate work contexts, channel routing and delegated work |
| Skills | Markdown, YAML, JSON Schema, tested handlers | Versioned knowledge, workflows and tools |
| Models | OpenAI, DeepSeek and local provider adapters | Provider-independent structured output and usage records |
| Connections | MCP client and server, native file/API adapters | Allowlisted tools with typed inputs and outputs |

Keep the first delivery small. Use SQLite and file-based fixtures first. Add external databases behind interfaces when their contract tests pass. The accounting records remain authoritative. Memory and analytical extracts can be rebuilt.

### 3.1 Runtime ownership

One controller owns each run. The Rust harness persists the work item, enforces policy, selects workers and controls completion. External runtimes are replaceable adapters. They do not add roles to the 301-role catalogue or entries to the 20 business connectors.

| Integration | Role bindings | Planned behavior | Hard boundary |
|---|---|---|---|
| R01 · DeepSeek DSH Super Agent | A00 planning, coordination and recovery, A14 development | Separate intake from execution. Bind each work item to an isolated session and workspace. Preserve progress and report back to its originating thread. Offer an optional DSH worker for authorized GitHub development issues in a dedicated checkout. | Local finance work uses the pattern without requiring DSH. The upstream prototype gets no client records, finance credentials, direct merge authority or production deployment access. |
| R02 · OpenClaw | A10 client service and A11 operations | Bind an authorized channel, account, conversation and sender to a workspace. Normalize the message into a task and return a reviewed result to the originating conversation. | Reject ambiguous bindings. Separate agent state and workspaces across clients. Channel identity alone cannot authorize a business action. |
| R03 · [Hermes Agent](https://github.com/NousResearch/hermes-agent) | A00-approved assignments to A01–A12, skill proposals for A14–A15 | Run a scoped specialist session with the evidence needed for a task. Return structured findings, missing facts, source references and proposed skills. | No global credentials, implicit memory writes, autonomous publication or unbounded delegation. A09 independently checks financial output. |

**Implementation contract.** Place adapters in `integrations/dsh/`, `integrations/openclaw/` and `integrations/hermes/`. Each exposes a versioned bridge for supported operations, health, cancellation, status and evidence. Pin reviewed upstream versions, licenses and runtime requirements before enabling them. Use supported APIs, plugins or a supervised local process as appropriate. Do not assume a shared upstream protocol. Disable native schedules, secondary chat listeners and unrestricted tools in managed workers. If isolation cannot be enforced, disable that adapter for client work.

**Local fallback.** The desktop can submit work directly to A00. Without outside runtimes or model credentials, deterministic local BRS checks still run. Do not silently reroute sensitive tasks to a remote provider.

## 4. Super-agent organization

### 4.1 Agent Catalogue

| Level | Responsibility |
|---|---|
| L0 – Human owner | Grant permissions, decide material exceptions and approve changes |
| L1 – A00 Master | Accept goals, route work, manage dependencies and collect evidence |
| L2 – A01–A16 | Twelve professional departments and four technical teams |
| L3 – Direct reports | A05 delegates to 12 costing leads. Other teams delegate to specialists. |
| L4 – Cost specialists | Each A05 lead delegates to ten specialist roles. |
| Execution resources | Skills and tools are available to authorized roles at each level. |

**29 super-agent roles + 272 specialist roles = 301 roles.** The 17 original leads include A00 and A05. A05 adds 12 leads below it. The 152 specialists outside A05 plus 120 costing specialists make 272. The following table counts leaf specialists only. Human users, tools and skills are excluded from this count.

| ID | Team | Specialists | Accountable output |
|---|---|---:|---|
| A00 | Master | 10 | Execution plan and final evidence index |
| A01 | Document intelligence | 10 | Source manifest and validated records |
| A02 | Invoice | 8 | Invoice register and discrepancies |
| A03 | Accounting | 12 | Balanced voucher drafts and close checklist |
| A04 | Reconciliation | 12 | Matched groups and bank reconciliation statement |
| A05 | Chief Cost Accounting & Cost Management Super Agent | 120 | Twelve teams, reconciled costs and decision support |
| A06 | Taxation | 12 | Versioned calculations and filing evidence |
| A07 | Payroll | 8 | Payroll reconciliation and exceptions |
| A08 | Risk | 10 | Ranked findings with evidence |
| A09 | Independent verification | 10 | Independent pass or blocking findings |
| A10 | Client service | 8 | Client file and reviewed communication |
| A11 | Operations | 10 | Work queues and resource reports |
| A12 | Reporting | 10 | Traceable management and financial reports |
| A13 | Agent librarian | 8 | Source-linked knowledge with access boundaries |
| A14 | Skill development | 8 | Tested and approved skill releases |
| A15 | Continuous improvement | 8 | Reviewed change proposals |
| A16 | MCP and infrastructure | 8 | Connector health and recovery records |

#### A00 · Master

| Specialist ID | Responsibility |
|---|---|
| A00.01 | Goal understanding |
| A00.02 | Strategic planning |
| A00.03 | Task decomposition |
| A00.04 | Agent selection |
| A00.05 | Resource allocation |
| A00.06 | Multi-agent coordination |
| A00.07 | Progress monitoring |
| A00.08 | Decision support |
| A00.09 | Recovery |
| A00.10 | Final evaluation |

#### A01 · Document intelligence

| Specialist ID | Responsibility |
|---|---|
| A01.01 | Document collection |
| A01.02 | PDF intelligence |
| A01.03 | Excel intelligence |
| A01.04 | OCR |
| A01.05 | Document classification |
| A01.06 | Data extraction |
| A01.07 | Document validation |
| A01.08 | Duplicate detection |
| A01.09 | Missing documents |
| A01.10 | Document archiving |

#### A02 · Invoice

| Specialist ID | Responsibility |
|---|---|
| A02.01 | Invoice collection |
| A02.02 | Invoice recognition |
| A02.03 | Invoice classification |
| A02.04 | Invoice verification |
| A02.05 | Invoice generation |
| A02.06 | Invoice coding |
| A02.07 | Input-output matching |
| A02.08 | Invoice risk detection |

#### A03 · Accounting

| Specialist ID | Responsibility |
|---|---|
| A03.01 | Company initialization |
| A03.02 | Chart of accounts |
| A03.03 | Ledger mapping |
| A03.04 | Transaction classification |
| A03.05 | Journal entry |
| A03.06 | Purchase accounting |
| A03.07 | Sales accounting |
| A03.08 | Payment accounting |
| A03.09 | Receipt accounting |
| A03.10 | Contra entry |
| A03.11 | Adjustment entry |
| A03.12 | Month-end closing |

#### A04 · Reconciliation

| Specialist ID | Responsibility |
|---|---|
| A04.01 | Bank statement processing |
| A04.02 | Ledger extraction |
| A04.03 | Exact matching |
| A04.04 | Partial matching |
| A04.05 | One-to-many matching |
| A04.06 | Many-to-one matching |
| A04.07 | Vendor reconciliation |
| A04.08 | Customer reconciliation |
| A04.09 | Four-flow reconciliation |
| A04.10 | Difference investigation |
| A04.11 | Unmatched transactions |
| A04.12 | BRS report |

<a id="a05-catalogue"></a>

#### A05 · Chief Cost Accounting & Cost Management Super Agent

**133 roles within A05** comprise one chief, twelve leads and 120 specialists. Activate only the roles needed for a particular company, plant, period, cost object and method. A05.01–04 own cost accounting, A05.05–08 manage standards and control, and A05.09–12 cover decisions and assurance. The teams and workflow below are original proposals inspired by Kingdee's published functions. They do not claim to reproduce proprietary implementation details.

| Lead | Department | Deliverable |
|---|---|---|
| A05.01 | Material cost | Quantity and value bridge by item and lot |
| A05.02 | Labour cost | Payroll-to-timecard reconciliation and exceptions |
| A05.03 | Overhead cost | Allocation schedule with drivers and residuals |
| A05.04 | Product and production costing | Cost sheets by order, unit and stage |
| A05.05 | Standard costing | Dated standard version and change report |
| A05.06 | Budget management | Approved baseline and volume-adjusted budget |
| A05.07 | Variance analysis | Reconciled variance bridge with source references |
| A05.08 | Cost control and reduction | Opportunities, owners and verified realized savings |
| A05.09 | Profitability | Contribution and full-cost views reconciled to results |
| A05.10 | Pricing | Scenario ranges and draft quotations for review |
| A05.11 | Management decisions | Alternatives with constraints, assumptions and sensitivities |
| A05.12 | Cost audit and verification | Working papers for independent A09 verification |

##### A05.01 · Material cost

| Specialist ID | Responsibility |
|---|---|
| A05.01.01 | Material classification |
| A05.01.02 | Purchase analysis |
| A05.01.03 | Price variance |
| A05.01.04 | Consumption |
| A05.01.05 | Usage variance |
| A05.01.06 | Mix variance |
| A05.01.07 | Yield variance |
| A05.01.08 | Scrap and wastage |
| A05.01.09 | Inventory valuation |
| A05.01.10 | Material optimization |

##### A05.02 · Labour cost

| Specialist ID | Responsibility |
|---|---|
| A05.02.01 | Employee cost collection |
| A05.02.02 | Direct labour |
| A05.02.03 | Indirect labour |
| A05.02.04 | Labour hours |
| A05.02.05 | Rate variance |
| A05.02.06 | Efficiency variance |
| A05.02.07 | Idle time |
| A05.02.08 | Overtime |
| A05.02.09 | Productivity |
| A05.02.10 | Labour optimization |

##### A05.03 · Overhead cost

| Specialist ID | Responsibility |
|---|---|
| A05.03.01 | Factory overhead |
| A05.03.02 | Administrative overhead |
| A05.03.03 | Selling overhead |
| A05.03.04 | Distribution overhead |
| A05.03.05 | Cost centre allocation |
| A05.03.06 | Primary apportionment |
| A05.03.07 | Secondary apportionment |
| A05.03.08 | Machine hour rate |
| A05.03.09 | Overhead absorption |
| A05.03.10 | Under/over absorption |

##### A05.04 · Product and production costing

| Specialist ID | Responsibility |
|---|---|
| A05.04.01 | Bill of materials |
| A05.04.02 | Manufacturing routing |
| A05.04.03 | Production order cost |
| A05.04.04 | Work in progress |
| A05.04.05 | Finished goods |
| A05.04.06 | Process costing |
| A05.04.07 | Job costing |
| A05.04.08 | Batch costing |
| A05.04.09 | Joint product costing |
| A05.04.10 | By-product costing |

##### A05.05 · Standard costing

| Specialist ID | Responsibility |
|---|---|
| A05.05.01 | Standard material rate |
| A05.05.02 | Standard material quantity |
| A05.05.03 | Standard labour rate |
| A05.05.04 | Standard labour hours |
| A05.05.05 | Standard overhead |
| A05.05.06 | Standard machine cost |
| A05.05.07 | Standard BOM |
| A05.05.08 | Standard cost roll-up |
| A05.05.09 | Historical cost comparison |
| A05.05.10 | Standard cost revision |

##### A05.06 · Budget management

| Specialist ID | Responsibility |
|---|---|
| A05.06.01 | Sales budget |
| A05.06.02 | Production budget |
| A05.06.03 | Purchase budget |
| A05.06.04 | Material budget |
| A05.06.05 | Labour budget |
| A05.06.06 | Overhead budget |
| A05.06.07 | Cash budget |
| A05.06.08 | Capital expenditure budget |
| A05.06.09 | Flexible budget |
| A05.06.10 | Master budget |

##### A05.07 · Variance analysis

| Specialist ID | Responsibility |
|---|---|
| A05.07.01 | Material variance |
| A05.07.02 | Labour variance |
| A05.07.03 | Variable overhead variance |
| A05.07.04 | Fixed overhead variance |
| A05.07.05 | Sales price variance |
| A05.07.06 | Sales volume variance |
| A05.07.07 | Sales mix variance |
| A05.07.08 | Capacity variance |
| A05.07.09 | Profit variance |
| A05.07.10 | Root cause analysis |

##### A05.08 · Cost control and reduction

| Specialist ID | Responsibility |
|---|---|
| A05.08.01 | Abnormal cost detection |
| A05.08.02 | Cost leakage |
| A05.08.03 | Waste reduction |
| A05.08.04 | Energy cost |
| A05.08.05 | Vendor comparison |
| A05.08.06 | Procurement optimization |
| A05.08.07 | Capacity optimization |
| A05.08.08 | Value engineering |
| A05.08.09 | Kaizen costing |
| A05.08.10 | Cost saving tracking |

##### A05.09 · Profitability

| Specialist ID | Responsibility |
|---|---|
| A05.09.01 | Product |
| A05.09.02 | Customer |
| A05.09.03 | Order |
| A05.09.04 | Branch |
| A05.09.05 | Department |
| A05.09.06 | Project |
| A05.09.07 | Channel |
| A05.09.08 | Contribution analysis |
| A05.09.09 | Segment |
| A05.09.10 | Profit bridge |

##### A05.10 · Pricing

| Specialist ID | Responsibility |
|---|---|
| A05.10.01 | Cost-plus pricing |
| A05.10.02 | Target costing |
| A05.10.03 | Marginal cost pricing |
| A05.10.04 | Minimum selling price |
| A05.10.05 | Quotation preparation |
| A05.10.06 | Tender costing |
| A05.10.07 | Discount impact |
| A05.10.08 | Pricing sensitivity |
| A05.10.09 | Transfer pricing support |
| A05.10.10 | Price revision |

##### A05.11 · Management decisions

| Specialist ID | Responsibility |
|---|---|
| A05.11.01 | Make or buy |
| A05.11.02 | Break-even analysis |
| A05.11.03 | Cost-volume-profit |
| A05.11.04 | Product mix optimization |
| A05.11.05 | Limiting factor |
| A05.11.06 | Special order |
| A05.11.07 | Shutdown decision |
| A05.11.08 | Outsourcing |
| A05.11.09 | Investment appraisal |
| A05.11.10 | What-if simulation |

##### A05.12 · Cost audit and verification

| Specialist ID | Responsibility |
|---|---|
| A05.12.01 | Cost records |
| A05.12.02 | Cost sheet |
| A05.12.03 | BOM |
| A05.12.04 | Inventory reconciliation |
| A05.12.05 | Cost centre checks |
| A05.12.06 | Cost-to-financial reconciliation |
| A05.12.07 | Allocation rules |
| A05.12.08 | Cost standards review |
| A05.12.09 | Audit evidence |
| A05.12.10 | Cost audit draft |

##### Migration from v1.2

Resolve old references using the catalogue version. The old two-part A05 IDs now designate leads. Reject unversioned legacy assignments with ambiguous meaning, preserve historical evidence and reissue active tasks only after review.

| Previous role | v1.3 destination |
|---|---|
| v1.2 A05.01 · Material cost | A05.01 |
| v1.2 A05.02 · Labour cost | A05.02 |
| v1.2 A05.03 · Overhead allocation | A05.03 |
| v1.2 A05.04 · Inventory accounting | A05.01.09 + A05.04.04 + A05.04.05 |
| v1.2 A05.05 · Product costing | A05.04 |
| v1.2 A05.06 · Project costing | A05.04.07 + A05.09.06 |
| v1.2 A05.07 · Standard costing | A05.05 |
| v1.2 A05.08 · Variance analysis | A05.07 |
| v1.2 A05.09 · Cost optimization | A05.08 |
| v1.2 A05.10 · Profitability analysis | A05.09 |

Preserve F19–F22 under A05. F19 cost carry-forward uses A05.04. F20 inventory uses A05.01.09 and A05.04. F21 projects and F22 R&D use project-tagged job costs through A05.04.07 with A03 ledger mapping and separate auxiliary records. A12 retains F24 reporting ownership. A05.12 prepares cost audit evidence. A09 verifies independently and cannot be bypassed by A05.

#### A06 · Taxation

| Specialist ID | Responsibility |
|---|---|
| A06.01 | Tax knowledge |
| A06.02 | Tax classification |
| A06.03 | Tax rates |
| A06.04 | Tax calculation |
| A06.05 | Tax reconciliation |
| A06.06 | Return preparation |
| A06.07 | Return verification |
| A06.08 | Authorized filing |
| A06.09 | Filing status |
| A06.10 | Tax evidence |
| A06.11 | Tax risk |
| A06.12 | Tax policy monitoring |

#### A07 · Payroll

| Specialist ID | Responsibility |
|---|---|
| A07.01 | Employee master |
| A07.02 | Attendance |
| A07.03 | Salary calculation |
| A07.04 | Leave management |
| A07.05 | Statutory contributions |
| A07.06 | Salary tax |
| A07.07 | Payroll verification |
| A07.08 | Payroll reporting |

#### A08 · Risk

| Specialist ID | Responsibility |
|---|---|
| A08.01 | Accounting risk |
| A08.02 | Operational risk |
| A08.03 | Compliance risk |
| A08.04 | Duplicate payment risk |
| A08.05 | Abnormal transactions |
| A08.06 | Revenue risk |
| A08.07 | Expense risk |
| A08.08 | Receivable aging |
| A08.09 | Payable aging |
| A08.10 | Risk scoring |

#### A09 · Independent verification

| Specialist ID | Responsibility |
|---|---|
| A09.01 | Mathematical checks |
| A09.02 | Debit-credit checks |
| A09.03 | Source document verification |
| A09.04 | Ledger checks |
| A09.05 | Balance checks |
| A09.06 | Rule compliance |
| A09.07 | Cross-system checks |
| A09.08 | Evidence verification |
| A09.09 | Independent recalculation |
| A09.10 | Final quality review |

#### A10 · Client service

| Specialist ID | Responsibility |
|---|---|
| A10.01 | Client onboarding |
| A10.02 | Customer profile |
| A10.03 | Query understanding |
| A10.04 | Communication drafting |
| A10.05 | Document reminders |
| A10.06 | Customer confirmation |
| A10.07 | Feedback analysis |
| A10.08 | Renewal management |

#### A11 · Operations

| Specialist ID | Responsibility |
|---|---|
| A11.01 | Task scheduler |
| A11.02 | Workload management |
| A11.03 | Deadline monitoring |
| A11.04 | Staff coordination |
| A11.05 | Performance analysis |
| A11.06 | Token monitoring |
| A11.07 | Cost monitoring |
| A11.08 | Resource management |
| A11.09 | Exception escalation |
| A11.10 | Daily operations summary |

#### A12 · Reporting

| Specialist ID | Responsibility |
|---|---|
| A12.01 | Trial balance |
| A12.02 | Profit and loss |
| A12.03 | Balance sheet |
| A12.04 | Cash flow |
| A12.05 | MIS reporting |
| A12.06 | Financial analysis |
| A12.07 | Budget reporting |
| A12.08 | Dashboard generation |
| A12.09 | Audit report preparation |
| A12.10 | Management summary |

#### A13 · Agent librarian

| Specialist ID | Responsibility |
|---|---|
| A13.01 | Knowledge collection |
| A13.02 | Knowledge classification |
| A13.03 | Knowledge retrieval |
| A13.04 | Memory management |
| A13.05 | Knowledge graph |
| A13.06 | SOP management |
| A13.07 | Document indexing |
| A13.08 | Knowledge versioning |

#### A14 · Skill development

| Specialist ID | Responsibility |
|---|---|
| A14.01 | Skill discovery |
| A14.02 | Skill builder |
| A14.03 | Skill testing |
| A14.04 | Skill validation |
| A14.05 | Skill optimization |
| A14.06 | Skill versioning |
| A14.07 | Skill distribution |
| A14.08 | Skill rollback |

#### A15 · Continuous improvement

| Specialist ID | Responsibility |
|---|---|
| A15.01 | Error analysis |
| A15.02 | Root cause analysis |
| A15.03 | Experience learning |
| A15.04 | Feedback learning |
| A15.05 | Performance evaluation |
| A15.06 | Improvement proposal |
| A15.07 | Regression testing |
| A15.08 | Improvement approval coordination |

#### A16 · MCP and infrastructure

| Specialist ID | Responsibility |
|---|---|
| A16.01 | MCP discovery |
| A16.02 | Tool registration |
| A16.03 | Connection monitoring |
| A16.04 | Permission monitoring |
| A16.05 | Database management |
| A16.06 | Backup |
| A16.07 | Infrastructure health |
| A16.08 | Recovery coordination |

### 4.2 Team execution contract

Each super agent uses the same controller with its own allowed child roles. It interprets the goal, selects specialists, constructs a dependency graph, allocates budgets, runs independent work in parallel, reviews outputs, escalates conflicts and submits one evidence package. Limit task depth, elapsed time, calls, retries and concurrency per client. Reject cyclic plans and assignments outside the parent scope.

Each role manifest must specify identity, role, goal, instructions, context, knowledge, memory scope, skills, tools, planner, executor, validator, permissions, recovery, evidence and learning policy. Role names convey no authority. A child inherits only the intersection of client policy, initiating user permissions and parent delegation.

When two roles overlap, keep one accountable output owner. A01 extracts documents, A02 verifies invoice content, A03 owns journal drafts, A04 owns matches, A09 independently recalculates and A12 renders reports. A00 cannot override a failed verification. A15 coordinates a proposed improvement and cannot approve it.

### 4.3 Task message example

```json
{
  "schema_version": 1,
  "goal_id": "demo-goal-01",
  "task_id": "demo-task-04",
  "parent_task_id": "demo-task-00",
  "run_id": "demo-run-01",
  "client_id": "SYNTHETIC-001",
  "company_id": "DEMO-BOOKS",
  "period": "2026-12",
  "from_agent": "A00",
  "to_agent": "A04",
  "capability": "F43",
  "goal": "Check whether the selected invoice agrees with its contract, delivery and receipt",
  "input_refs": ["contract-1", "delivery-1", "invoice-1", "receipt-1"],
  "permissions": ["read_scoped_documents", "prepare_report"],
  "rule_version": "demo-1",
  "max_attempts": 3,
  "expected_output": "consistency_report"
}
```

The receiving service validates identity and scope against stored permissions. The result must carry the same run and task IDs, status, source references, rule and skill versions, output references, warnings, exceptions, usage and a verification result.

### 4.4 Cross-runtime handoffs

1. OpenClaw accepts an allowlisted request. Resolve the workspace from the authenticated binding and deduplicate using channel, account and event ID. Store an opaque conversation reference and omit message bodies from routine logs.
2. A00 creates or resumes a work item. Persist its run ID, parent, permitted actions, input snapshot, budget, deadline and return route. A follow-up can resume only the same authorized scope.
3. A13 retrieves permitted memory. A00 dispatches a bounded subtask to Hermes with the section 4.3 envelope, approved context and an allowlist of tools. All further delegation consumes the same parent budget and requires a recorded child ID.
4. Hermes submits an evidence-backed draft. Reject malformed responses, stale snapshots and unsupported claims. A09 recalculates financial totals. Any proposed skill stays private until section 9.1 review.
5. The human reviews the exact outbound payload and destination. A10 sends through the authorized channel once, records the receipt and reconciles ambiguous outcomes. A13 separately considers approved facts for retention.

**Repository work follows a separate route.** An authorized GitHub request can open an R01 work item in a clean checkout with synthetic fixtures. Return tests and a proposed diff or reviewed pull request to the origin. Keep repository sessions and memory separate from accounting work.

## 5. Part 10 · Capability register

The owner coordinates contributors. Each capability needs a typed input, output schema, executable handler, error states, evidence and tests for success, invalid input and denied access. A catalogue entry or placeholder response never counts as a completed capability.

### 5.1 Documents and invoices

| ID | Owner | Capability | Expected evidence or result |
|---|---|---|---|
| F01 | A02 | Invoice collection | Source register with origin and date |
| F02 | A02 | Invoice recognition | Extracted fields linked to page or cell |
| F03 | A02 | Invoice classification | Document type with confidence |
| F04 | A02 | Invoice verification | Supplier, date, tax and total checks |
| F05 | A02 | Invoice issuance | Approved issue request and receipt |
| F06 | A02 | Invoice coding | Validated item and tax codes |
| F07 | A02 | Input-output invoice matching | Linked invoices and unmatched lines |
| F08 | A02 | Invoice risk detection | Exceptions with supporting records |
| F09 | A01 | Receipt recognition | Structured receipt and original reference |
| F10 | A01 | Bank document extraction | Normalized statement with control totals |

### 5.2 Accounting and management

| ID | Owner | Capability | Expected evidence or result |
|---|---|---|---|
| F11 | A03 | Account initialization | Opening balance and company profile checks |
| F12 | A03 | Transaction classification | Suggested transaction type and evidence |
| F13 | A03 | Ledger mapping | Approved client-specific ledger reference |
| F14 | A03 | Voucher generation | Balanced draft with duplicate key |
| F15 | A03 | Journal entry preparation | Debit and credit lines with source IDs |
| F16 | A03 | Accounting adjustments | Before and after comparison for approval |
| F17 | A04 | Automatic settlement | Allocation proposal and confirmed settlement status |
| F18 | A12 | Financial statement generation | Statements tied to trial balance |
| F19 | A05 | Cost carry-forward | Opening to closing cost bridge |
| F20 | A05 | Inventory ledger | Quantity and value movement report |
| F21 | A05 | Project accounting | Project expense allocation |
| F22 | A05 | R&D expense accounting | Auxiliary expense register |
| F23 | A03 | Month-end review | Completion checklist and unresolved items |
| F24 | A12 | Management accounting | Period comparisons with explanations |

### 5.3 Tax and payroll

| ID | Owner | Capability | Expected evidence or result |
|---|---|---|---|
| F25 | A06 | Tax category identification | Applicable category and rule source |
| F26 | A06 | Tax rate identification | Rate and effective dates |
| F27 | A06 | Tax calculation | Reproducible calculation worksheet |
| F28 | A06 | Tax return preparation | Draft return mapped to accounts |
| F29 | A06 | Return verification | Cross-form differences and blockers |
| F30 | A06 | Batch tax filing | Per-entity approval and submission reference |
| F31 | A06 | Filing status monitoring | Accepted, pending or rejected status |
| F32 | A06 | Tax evidence collection | Receipt linked to submission ID |
| F33 | A07 | Employee information confirmation | Confirmed changes and unresolved questions |
| F34 | A06 | Individual tax filing | Employee-level result or exception |
| F35 | A07 | Social insurance query | Authorized response and retrieval time |
| F36 | A07 | Employee registration | Approved request and acknowledgement |
| F37 | A06 | Annual tax settlement | Annual bridge to periodic returns |
| F38 | A06 | Abnormal tax status detection | Suspended workflow with escalation |

### 5.4 Risk, service and operations

| ID | Owner | Capability | Expected evidence or result |
|---|---|---|---|
| F39 | A08 | Accounting risk review | Findings by rule and source |
| F40 | A08 | Operational risk review | Process deviations and owners |
| F41 | A08 | Receivable aging | Aging buckets reconciled to ledger |
| F42 | A08 | Payable aging | Aging buckets reconciled to ledger |
| F43 | A04 | Business consistency | Contract, goods or service, invoice and funds comparison |
| F44 | A06 | Policy monitoring | Proposed rule update with effective date |
| F45 | A10 | Speech recognition | Reviewable transcript with uncertainty markers |
| F46 | A10 | Customer query | Response draft with supporting facts |
| F47 | A10 | Monthly confirmation | Client checklist and delivery status |
| F48 | A10 | Customer reply recognition | Proposed updates requiring confirmation |
| F49 | A10 | Customer profile retrieval | Authorized profile with sources |
| F50 | A10 | Renewal support | Renewal queue and draft reminder |
| F51 | A10 | Referral support | Consent-checked handoff draft |
| F52 | A10 | Customer requirement analysis | Structured tasks and missing inputs |
| F53 | A10 | Feedback analysis | Issues and suggested follow-up |
| F54 | A11 | Staff performance monitoring | Review time, workload and rework statistics |
| F55 | A11 | Pending task monitoring | Queue by client, age and owner |
| F56 | A11 | Response delay reminder | Configurable overdue alert |
| F57 | A11 | Filing progress tracking | Portfolio status with missing evidence |
| F58 | A11 | AI usage monitoring | Requests and tokens by model and task |
| F59 | A11 | Resource quota management | Budget enforcement and alerts |
| F60 | A12 | Financial management reports | Reviewed performance report with drill-down |

BRS is a workflow combining F10, F12, F13, F17, F23 and F43 where relevant. Bank-to-book matching can run with a statement and ledger alone. Four-flow matching requires the additional commercial documents and must show missing evidence explicitly.

## 6. Part 11 · Human and AI collaboration

### 6.1 Operating modes

| Mode | Permitted behavior |
|---|---|
| L0 | Read authorized records only |
| L1 | Analyze, classify and flag exceptions |
| L2 | Prepare drafts, reports and proposed corrections |
| L3 | Execute the exact approved operation after rechecking permission |
| L4 | Pre-authorized low-risk operations such as scheduled local reports |

These mode codes are separate from the organizational levels in section 4.1. A higher mode cannot bypass a connector restriction. Require a human decision for external communications, official submissions, ledger posting, enrollment and changes to approved rules. Reject attempts by the same execution identity to approve its own change.

### 6.2 Durable task state

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Running
    Running --> NeedsInput
    NeedsInput --> Queued
    Running --> Verifying
    Verifying --> Review
    Review --> Queued
    Verifying --> AwaitingApproval
    AwaitingApproval --> Rejected
    AwaitingApproval --> Executing
    Executing --> ReadBack
    ReadBack --> Review
    ReadBack --> Completed
    Verifying --> Completed
    Running --> RetryWait
    RetryWait --> Queued
    RetryWait --> Failed
    Completed --> [*]
    Rejected --> [*]
    Failed --> [*]
```

- Save checkpoints, deadlines, attempts and evidence before acknowledging work. Use leases to recover abandoned jobs. Allow cancellation before side effects. For in-flight changes, reconcile the external result first.
- Retry transient reads with bounded backoff. If an external write times out, query the destination using a stable business reference. Hold an uncertain outcome for review. Never repeat a write blindly.
- Bind approval to client, company, period, operation, destination, draft digest, rule version and expiry. Invalidate approval after any material change. Reconcile actual results against the approved draft.
- Record the reviewer, decision, evidence and timestamp. Corrections create linked revisions. Preserve the original source and the rejected proposal.

### 6.3 Exception handling

| Condition | Required handling | Resume condition |
|---|---|---|
| Missing or unreadable document | A01 marks the affected source and A10 drafts a request | Replacement or verified transcription |
| Two plausible matches | A04 shows candidates, references and amounts | Reviewer chooses or supplies evidence |
| Incorrect ledger or unbalanced voucher | A09 blocks posting and sends details to A03 | Recalculation passes |
| Missing rule, policy conflict or closed period | Route to authorized specialist | Effective rule or permitted period established |
| Access denied or provider unavailable | Stop the affected action and preserve draft | Authorized connection becomes available |
| External action outcome unknown | Freeze that operation and inspect destination | Confirmed receipt or explicit reconciliation decision |

## 7. Part 12 · One workflow per client

Each workspace owns its business profile, company identifiers, jurisdiction, financial year, chart of accounts, bank accounts, licensed services, assigned staff, approved skills, allowed tools, budget, schedule and retention policy. Enforce scope on storage, cache, retrieval, exports and background jobs. Test isolation with identical document numbers in different companies.

| Engine | Inputs and decisions | Output |
|---|---|---|
| Initialization | Review historical books, opening balances, accounting methods and client tags | Approved company profile, ledger map and opening exceptions |
| Collection | Read PDF, images, CSV, Excel, authorized attachments and APIs. Record source fingerprints and field provenance | Normalized records, extraction confidence and missing inputs |
| Posting and settlement | Resolve parties and accounts, calculate entries, link payments, detect existing records | Proposed vouchers, allocations and settlement differences |
| Risk warning | Check duplicates, amounts, aging, relevant rules, missing records and abnormal balances | Prioritized findings, owners and resolution evidence |

The workflow builder stores a versioned definition with triggers, inputs, conditions, dependencies, roles, skills, tools, retries, deadlines, approval gates and output schema. Run a dry preview before activation. Each active run pins its definition until completion.

### 7.1 First end-to-end scenario

1. Import a bank statement and ledger for one synthetic company. Check dates, signed amounts, currency, opening and closing control totals.
2. Normalize references and transaction direction. Keep original rows. Separate repeated file imports from genuine same-value transactions.
3. Match unique reference, amount and currency. Then consider party, date window and split or grouped amounts. Enforce one allocation per amount consumed. Route conflicting candidates to review.
4. Separate timing differences, charges, duplicate candidates and unexplained rows. A09 recalculates the bridge from both balances and verifies every source row is accounted for.
5. A12 exports a BRS, exception workbook and evidence index. Display unresolved differences explicitly. Mark the period reconciled only after the bridge and all required reviews pass.
6. Optional later step: draft corrections and present a before-and-after comparison. Post only after approval and confirm by reading the saved records.

### 7.2 Monthly close

Collect documents → validate completeness → prepare vouchers → run reconciliation, tax checks and cost analysis on the same snapshot → verify → resolve exceptions → approve any changes → read back → regenerate reports. If inputs change, rerun affected checks. Hold closing when a required module is incomplete. Keep reports visibly provisional until checks pass.

<a id="cost-workflows"></a>

### 7.3 A05 · Cost accounting and management workflows

**Inputs.** Pin client, company, plant, period, currency, method, policy, unit conversions, costing run ID and source revisions. Extract ledger and inventory data through C01–C08 and labour through C14 where available. Require approved bills of materials (BOM), routings, time sheets, capacity, production orders and work-in-progress (WIP) from the ERP or controlled imports. Record missing fields explicitly. A ledger alone cannot establish production cost.

| Engine | How it works | Required output |
|---|---|---|
| E1 · Actual cost | Assign direct material, labour and expenses once. Allocate eligible overhead by effective drivers. Reconcile opening WIP + eligible inputs against finished output, closing WIP, losses and credits. | Product, order and cost-centre sheets with quantities, allocations, rounding and unabsorbed balances |
| E2 · Standard cost roll-up | Validate dated BOM and routing. Convert units, calculate from components through subassemblies to finished goods and track labour, machine and overhead rates. Reject loops and ambiguous versions. | Versioned standard per unit, component tree and change from prior standard |
| E3 · Continuous monitoring | On approved imports or scheduled checks, compare receipt prices, issues, yields, labour hours, WIP, stock, overhead rates, allocation bases and budget against thresholds. Separate a rate change from a change in activity volume. | Source-linked alert with amount at risk, confidence, responsible party and due date |
| E4 · Cost management intelligence | Compare contribution, profitability, pricing, vendor, make-or-buy and constrained production scenarios. Keep forecast inputs separate from actuals. | Ranked options, assumptions, quality and capacity limits, sensitivity and realized savings tracker |

Use Rust decimal calculations and explicit units. Report selling and distribution costs separately from inventory valuation. Apply only policy-eligible costs to production. For a straightforward batch with no losses or credits, completed cost equals opening WIP plus eligible period inputs less closing WIP. Divide by completed quantity only when positive. Separate cost of goods sold from cost of production through the finished inventory bridge.

For material variance, adopt positive as adverse for cost increases. At actual output the price effect is actual quantity used × (actual price − standard price). The usage effect is standard price × (actual quantity used − allowed quantity). Their sum must equal actual material cost less the allowed standard cost. Keep purchasing and consumption timing differences separate. A hypothesis about a supplier or process remains unconfirmed until supported by source records.

### 7.4 Proposed 36-step cost close

Each step records owner, inputs, result, evidence and status. Mark inapplicable steps with a policy reason. A blocked prerequisite prevents dependent release. Pin the evidence snapshot and rerun affected steps after a correction. Steps 33–36 remain mandatory for an official close. Where a connector cannot close, require a verifiable manual receipt before reporting success.

| Step | Operation | Step | Operation |
|---:|---|---:|---|
| 1 | Select company and plant | 19 | Apportion primary pools |
| 2 | Freeze accounting period and source snapshot | 20 | Allocate service centres |
| 3 | Select approved costing method and policy | 21 | Absorb overhead and expose residuals |
| 4 | Validate centres and drivers | 22 | Reconcile production quantities |
| 5 | Validate products and units | 23 | Validate opening WIP |
| 6 | Validate BOM versions, routes and cycles | 24 | Value closing WIP |
| 7 | Reconcile opening inventory | 25 | Account for process losses |
| 8 | Collect purchase data | 26 | Allocate joint and by-product costs |
| 9 | Match material receipts | 27 | Compute actual product costs |
| 10 | Check issues and returns | 28 | Compare with frozen standards |
| 11 | Calculate consumption | 29 | Explain and reconcile variances |
| 12 | Separate scrap, rework and waste | 30 | Reconcile inventory movements |
| 13 | Collect payroll and time records | 31 | Bridge cost and financial accounts |
| 14 | Calculate labour cost | 32 | Rank exceptions by impact |
| 15 | Collect machine hours | 33 | Obtain independent A09 verification |
| 16 | Collect direct expenses | 34 | Collect professional approval for the exact snapshot |
| 17 | Gather overhead pools | 35 | Execute authorized close and read back status |
| 18 | Classify overhead by function and behavior | 36 | Release reviewed reports and archive evidence |

### 7.5 Costing methods library

| Group | Planned methods |
|---|---|
| Measurement and comparison | Absorption, marginal, standard |
| Activity and resource drivers | Activity-based costing (ABC), time-driven ABC |
| Design and continuous improvement | Target, Kaizen, life-cycle |
| Production and services | Process, job, batch, contract, service, operating, joint product |
| Management perspectives | Throughput accounting, lean accounting, environmental costing |

Each of the 18 methods needs a versioned skill with applicability, units, required fields, worked examples, limitations and independently checked fixtures. Allow complementary methods in separate views. Never merge different costing bases into a single posting. Mark unsupported methods unavailable until tested.

## 8. Part 13 · MCP and integrations

The gateway operates as an MCP client to approved servers and exposes selected internal operations through an MCP server. Some integrations will use native adapters behind the gateway. Each connector has a capability manifest, configuration validation, health checks, tool-level permissions, timeout policy, typed responses, audit records and explicit availability state.

| ID | Connector target | Stage | First useful operation |
|---|---|---|---|
| C01 | Filesystem | P1 | Read allowlisted workspace files |
| C02 | Excel and CSV | P1 | Parse and validate a statement |
| C03 | PDF | P1 | Extract page-linked fields |
| C04 | OCR | P1 | Return fields with confidence |
| C05 | Accounting | P1 | Validate journal drafts |
| C06 | Tally | P1 | Read ledgers and vouchers, then test approved import and read-back |
| C07 | Database | P1 | Run scoped parameterized queries |
| C08 | Reconciliation | P1 | Produce match groups and differences |
| C09 | Gmail | P2 | Read authorized attachments and prepare drafts |
| C10 | Google Drive | P2 | Retrieve selected versioned documents |
| C11 | Google Sheets | P2 | Read selected ranges and preview edits |
| C12 | Communication | P2 | Prepare reviewed messages |
| C13 | Reporting | P2 | Export workbooks and reports |
| C14 | Payroll | P2 | Validate employee and payroll inputs |
| C15 | Taxation | P3 | Prepare jurisdiction-specific drafts |
| C16 | Banking | P3 | Read authorized statements |
| C17 | Government portals | P3 | Retrieve a permitted status or receipt |
| C18 | SATP | Access dependent | Validate supported document and status exchange |
| C19 | Tencent ClawPro | Access dependent | Test permitted task and usage exchange |
| C20 | WeCom | Access dependent | Receive authorized requests and preview replies |

### 8.1 External boundaries

- SATP and Tencent integrations depend on permitted interfaces, vendor documentation, account access and test environments. Do not assume public endpoints or access to private workflows. Validate each operation independently.
- Separate a model endpoint such as Tencent Cloud TI / DeepSeek from the ClawPro assistant and WeCom transport. An enabled model never grants permission to read a client ledger. Map any inbound identity to an authorized workspace before retrieval.
- Use contract fixtures and simulators while access is unavailable. Track each operation as planned, simulated, sandbox-tested, live-verified or blocked, with last test date and evidence. Disable unavailable actions in the UI.
- Never put secrets in prompts or source control. Store local credentials in the OS credential store and server secrets in a dedicated secret service. Validate tool inputs, treat documents as untrusted data and redact logs.

## 9. Part 14 · Skills, memory and controlled learning

### 9.1 Skill packages

Knowledge skills encode sourced rules. Workflow skills encode ordered or parallel work. Execution skills invoke tools with limited authority. A skill may be shared across departments with distinct permissions.

Each package contains `SKILL.md`, `manifest.yaml`, `input.schema.json`, `output.schema.json`, `rules.yaml`, `permissions.yaml`, `examples/`, `tests/` and `CHANGELOG.md`. Declare owner, version, sources, jurisdiction, effective dates, dependencies and rollback target. Only reviewed handlers may execute.

Draft → validate structure and permissions → test with fixtures → independent review → publish immutable version → install for selected agents → monitor → retire or roll back. Personal drafts stay private until approved for sharing.

### 9.2 Memory policy

| ID | Memory | Stored material and boundary |
|---|---|---|
| M01 | Working | Temporary task inputs, clear on completion |
| M02 | Session | Scoped conversation state under retention policy |
| M03 | Episodic | Completed runs and evidence references |
| M04 | Semantic | Sourced professional definitions and rules |
| M05 | Procedural | Approved SOP and skill versions |
| M06 | Client | Private preferences and account mappings |
| M07 | Transaction | References to authoritative records |
| M08 | Correction | Approved correction, reason, scope and reviewer |
| M09 | Error | Redacted failure pattern and recovery outcome |
| M10 | Performance | Time, usage, verification and rework metrics |
| M11 | Organizational | Reviewed, de-identified reusable knowledge |
| M12 | Long-term | Explicitly retained, periodically revalidated facts |

Filter by tenant, company, role, period and current permissions before searching. Attach provenance and expiry. Support correction, revocation and deletion under retention policy. A changed rule supersedes earlier guidance without rewriting evidence from prior runs.

**Knowledge graph.** Connect client, company, period, ledger, voucher, invoice, vendor, contract, delivery, bank transaction, tax record, supporting document, reviewer and approval. Tag relationships as proposed or verified. A user must be able to trace a reported amount back to a source row without exposing another client's records.

### 9.3 Continuous learning

A15 records verified outcomes and failures, groups root causes and proposes a scoped change. A14 tests the candidate against held-out examples and prior failures. A13 checks provenance, removes sensitive context from shared material and manages version history. A human reviewer may publish, reject or roll back. Never let an agent grant itself new permissions, change live policies or train on client data automatically.

Track match precision, missed matches, exception rates, review time, rework, latency, provider usage and actual cost separately. Compare models on the same reviewed cases. Block releases that break previously passing financial or access-control tests.

### 9.4 Hindsight memory service

**Decision.** Use the MIT-licensed [Hindsight core](https://github.com/hindsightai/hindsight) as the default self-hosted agent memory service for connected deployments. Both OpenClaw and Hermes have published Hindsight integration paths. The selected design puts one Rust broker in front of the service so A13 enforces the same authorization, retention and evidence rules for every runtime. No hosted memory account is required. Use locally approved models for embeddings, extraction and synthesis. Self-hosting alone does not guarantee that a model call stays local.

| Candidate | Fit for this plan | Decision |
|---|---|---|
| Hindsight | Bank-scoped retain, recall and reflect operations, plus published examples for both agent runtimes | Preferred for shared, reviewed agent experience |
| [Mem0 OSS](https://github.com/mem0ai/mem0) | Self-hostable alternative for extracting and retrieving memories | Keep as a benchmark alternative if the selected service misses resource or retrieval targets |
| [PostgreSQL + pgvector](https://github.com/pgvector/pgvector) | Direct control over SQL and similarity retrieval, with application-owned extraction and consolidation | Baseline for retrieval comparisons |
| SQLite | Minimal local deployment, deterministic lookup and durable job state | Required offline path, no semantic recall claims |

**Data placement.** Keep M01 in the current run. Keep M02 in a scoped session store with expiry. Keep M03, M07 and M10 in protected operational records. Version M04 and M05 in the knowledge and skill registries. Hindsight may index approved summaries from M03–M06, M08–M09 and M11–M12 with source references. Preserve authoritative corrections in SQL. Never retain raw bank statements, tax IDs, payroll details, credentials, complete conversations or unreviewed client messages in shared agent memory.

**Broker methods are project interfaces.**

| Method | Policy and result |
|---|---|
| Retain | Verify reviewer, purpose, source revision, client and expiry. Redact sensitive fields. Deduplicate by scope, source revision and fact ID. Persist the receipt against the approved record. |
| Recall | Derive the bank server-side from environment, tenant, company and access domain. Enforce authorization before retrieval and validate each result again. Apply period, expiry, relevance and token limits. Return cited evidence or an empty result. |
| Reflect | Synthesize from scoped evidence only. Treat the result as an advisory draft. Contradictions require review. Never promote a reflection into policy, a posting or an approval. |
| Revoke or correct | Block stale facts in the broker immediately. Purge cached copies, propagate deletions or replacements to the service and check that old material cannot be recalled. Rebuild the affected bank from approved sources if necessary. |

**Isolation and recovery.** Use opaque bank identifiers, separate credentials or service instances across trust boundaries and private service endpoints. A bank name alone is insufficient authorization. Keep organization-wide knowledge in a separately reviewed, de-identified bank. Disable automatic transcript capture and competing writes in OpenClaw and Hermes. Neither runtime receives a general Hindsight credential. Only the broker may call the service. If a native plugin cannot enforce these rules, use the broker tool exclusively.

Record approved updates in a durable outbox. During an outage, continue local deterministic checks, show degraded recall and queue only approved updates. Recheck scope, expiry and revocation before replay. Suppress duplicates after restart. For an upgrade, rebuild from the authoritative approved record set, compare recall and roll back via the provider interface if needed.

<a id="ontology"></a>

### 9.5 Open-source financial and cost ontology

| Component | Planned use |
|---|---|
| FIBO | Reuse relevant party, contract and financial concepts. Pin the source release and record mappings and license notices. |
| RDF and OWL | Define an application-owned vocabulary for ledgers, vouchers, invoice lines, payments, allocations, cost objects and production. Version stable identifiers and effective dates. |
| Protégé | Optional desktop authoring and review. Publish vocabulary files through change review. |
| Oxigraph | Embedded Rust RDF store for SPARQL queries over a rebuildable projection. Keep the published schema separate from private instance data. |
| Rudof + SHACL | Validate explicit data constraints and store violations by entity, property, rule and source. Test supported shapes before release. |
| Hindsight | Retain reviewed experience and explanations with links to approved facts under section 9.4. |

Oxigraph replaces the optional SurrealDB graph projection in the default plan. No second graph service is required. SQL remains authoritative for postings and approvals. Use OWL for definitions, SHACL for data constraints and Rust for financial invariants. Do not assume an OWL reasoner is automatically available.

```mermaid
flowchart TD
    P[Product] --> B[Versioned BOM]
    B --> M[Material]
    M --> R[Receipt line]
    R --> I[Invoice line]
    I --> V[Voucher]
    V --> L[Ledger]
    I --> S[Settlement]
    S --> T[Bank transaction]
    P --> O[Production order]
    O --> C[Cost centre]
    C --> D[Labour, machines and overhead]
    O --> U[Material issues]
    U --> M
    O --> A[Actual cost]
    A --> X[Variance]
    B --> F[Standard cost]
    F --> X
```

**Publication flow.** Read an approved snapshot, map records to stable scoped IDs, validate in a staging graph, run reconciliation checks and atomically publish the validated revision. A failed refresh keeps the last validated graph visible with a stale flag. Block the close if graph and ledger revisions disagree. Retain source record IDs, transformation versions and reviewers on derived facts. Never treat a suggested match as verified.

**Scope and queries.** Serve approved parameterized SPARQL templates through A13 and the existing gateway. Use separate client stores with server-side access checks, bounded results and no unrestricted model-generated updates. For each variance, trace the relevant BOM or rate, order, issue, receipt, invoice and ledger record. Support reverse lookup from payment to invoice to voucher. Missing edges yield an incomplete-evidence finding.

**Validation fixtures.** Require an invoice issuer, a voucher company and period, a referenced payment, valid dates, units and a ledger group. Reject cross-company references. Check cycles, missing conversions, balanced journals, allocation totals and duplicate use of amounts in Rust. Test schema migrations and rebuild the graph from SQL before switching versions.

## 10. Control centre and repository layout

| Area | Planned screens | Essential interaction |
|---|---|---|
| Overview | Home, AI chat, Agent centre | Set a goal and inspect delegated work |
| Delivery | Client centre, Workflow builder, Task centre | Preview scope, trigger, pause and resume |
| Control | Approval centre, Exception centre, Audit trail | Inspect evidence, approve a precise change or request correction |
| Integration | MCP centre, Skill library, Settings | Inspect tool availability, version and permissions |
| Knowledge | Memory explorer, Knowledge graph, Document centre | Trace the source and correct scoped facts |
| Finance | Accounting, Reconciliation, Reports | Review differences and export verified results |
| Operations | AI usage | Review quotas, latency, usage and budget |

These 19 core screens share a visible client, company, period and operating mode. Every result distinguishes draft, verified, approved and externally confirmed states.

### 10.1 Cost workspace

Provide 18 specialized views inside the control centre. Share client, period, currency, method and actual/standard/scenario filters. Every summary drills through to the supporting calculation and evidence. Restrict employee-level detail to authorized roles.

| Area | Views |
|---|---|
| Production | Cost overview, product costing, BOM explorer, material intelligence, labour intelligence, overhead centre |
| Control | Cost centre analysis, standard costing, variance dashboard, budget control, profitability, cost reduction |
| Decisions and assurance | Pricing simulator, what-if analysis, cost audit, exception centre, knowledge graph, management reports |

### 10.2 Repository layout

| Proposed path | Contents |
|---|---|
| `ontology/` | Vocabulary, FIBO mappings, SHACL shapes, version manifest, query templates and synthetic fixtures |
| `crates/costing/`, `agents/A05/`, `workflows/cost-close/` | Calculation kernels, team manifests and 36-step close |
| `apps/desktop/`, `apps/dashboard/`, `apps/server/` | Desktop wrapper, dashboard and local API |
| `crates/agent-core/`, `crates/harness/`, `crates/orchestrator/` | Contracts, delegation and execution |
| `crates/workflow/`, `crates/scheduler/` | Versioned workflows and durable queue |
| `crates/memory/`, `crates/knowledge/`, `crates/learning/` | Scoped retrieval, graph and improvement proposals |
| `crates/accounting/`, `crates/verification/`, `crates/approval/` | Decimal calculations, independent checks and decisions |
| `crates/mcp-gateway/`, `crates/security/`, `crates/audit/` | Tool access, identity, evidence and redaction |
| `agents/`, `skills/`, `workflows/`, `schemas/` | Versioned definitions and contracts |
| `integrations/`, `crates/memory/src/hindsight/` | Runtime bridges and broker adapter, contract tests and isolated fixtures |
| `connectors/`, `providers/`, `migrations/` | Business adapters, models and database upgrades |
| `tests/`, `examples/`, `docs/`, `.github/workflows/` | Synthetic scenarios, manuals, CI and builds |

## 11. Implementation sequence

Deliver incremental changes with tests, migration notes and a runnable demonstration. Keep a capability matrix linked to IDs in this plan. Each phase inherits the preceding release checks.

| Phase | Build | Exit evidence |
|---|---|---|
| 1 · Foundation | Rust workspace, configuration, SQLite, identities, client isolation, audit, synthetic data and CI | Two companies with overlapping IDs cannot read each other's data |
| 2 · Agent runtime | Role loader, A00 planning, child delegation, provider adapters, budgets, durable state and recovery | Interrupted task resumes once and cyclic plans are rejected |
| 3 · Skills and memory | Package validation, scoped retrieval, correction history, graph interface and rollback | Approved mapping is reused only for its client and effective period |
| 4 · Gateway and first BRS | File, ledger and reconciliation tools, A01/A03/A04/A09/A12, local report export | Reproducible offline BRS plus discrepancy report and evidence index |
| 5 · Professional coverage | Remaining roles and F01–F60 handlers, four engines, jurisdiction packs and connector tests | Coverage matrix ties each function to fixtures and real or simulated operations |
| 6 · Collaboration | Review queues, client follow-up, approvals, staff assignment and receipts | Stale approvals fail and a timed-out write cannot produce a duplicate |
| 7 · User experience | Desktop and web screens, language selection, accessibility and operator help | User completes the BRS scenario, resolves a discrepancy and exports evidence |
| 8 · Release validation | Load, recovery, provider failures, Windows installer and backup restoration | Reproducible build, installation guide, tested restore and known-limitations report |

### 11.1 Runtime delivery gates

- **Phase 2:** implement the DSH-style work-item lifecycle, deduplication and scoped session restoration. Exercise the optional DSH repository worker separately on a synthetic issue.
- **Phase 3:** implement the Hindsight broker and offline fallback. Benchmark against a versioned set of approved facts, corrections and unrelated clients. Record recall at five results, stale returns, latency, peak memory, index size and model cost. Compare the same cases with the local baseline. Document a resource budget before enabling by default.
- **Phases 4–6:** connect the OpenClaw and Hermes bridges. Run one authorized request from channel to draft, independent review, approved reply and memory update. Verify the same BRS can run with all bridges disabled.
- **Phases 7–8:** show runtime health, pending memory approvals, degraded operation and last verified connector versions in the existing screens. Publish setup, migration, disabling and rollback procedures.
- **Release tests:** replay the same event twice, resume after a worker crash, deny a wrong-client follow-up, reject unauthorized tool use, prevent direct worker sends and assert no duplicate side effects. Seed two clients with identical names and different ledger mappings. Require zero cross-client returns, zero revoked facts, zero unapproved writes and no duplicate retained facts after replay. Inspect local logs and model requests for sensitive data.

### 11.2 Acceptance suite

- **Known balance test.** Synthetic books close at 10,000. The bank statement closes at 10,950. Adding an outstanding cheque of 1,000 and subtracting an unrecorded bank fee of 50 from the book balance must yield 10,950. Show the cheque as timing and the fee as a proposed adjustment. After recording the fee in a test ledger, show the revised book balance of 9,950 and no second fee.
- **Matching ambiguity.** Two same-value candidates with inadequate references remain open. A split payment and a grouped receipt each consume only their own amounts. Reimporting the same source creates no additional vouchers.
- **Evidence.** Every reported total drills down to source rows. Independent verification blocks an altered amount, mismatched currency or unbalanced draft. Missing data never becomes a silent zero.
- **Isolation.** Wrong-client reads, exports, model context, tool calls, memory retrieval and approval reuse all fail. Payment authority cannot be acquired by text embedded in an uploaded document.
- **Recovery.** Stop workers before and after an external acknowledgement. Restore pending state, reconcile remote actions and verify no duplicate posting. Prove a backup can restore both records and evidence.
- **Scale.** Run 250 synthetic client workflows with bounded workers. Publish hardware, data volume, elapsed time, peak memory, queue delays, failure rate and cost. Require zero cross-client leakage, lost terminal results and duplicate effects.
- **Connector truth.** Failure or missing credentials produce a clear blocked state. A simulated receipt cannot mark a live filing complete. A live integration requires an authorized test and recorded confirmation.
- **Release.** Run formatting, linting, unit, contract, integration and UI tests. Publish a role and capability coverage report, connector status, unresolved defects, user guide and verified Windows build instructions. Only mark the full scope complete when each required deliverable has evidence.

<a id="cost-gates"></a>

### 11.3 Ontology and costing delivery gates

Use the main roadmap for sequencing. Design schemas in phases 1–3, integrate after the phase 4 BRS demonstration, deliver costing in phases 5–7 and verify all supported combinations in phase 8.

| Order | Deliverable | Acceptance evidence |
|---:|---|---|
| 1 | Cost data model and ontology | Versioned RDF, FIBO mappings and positive and negative SHACL fixtures |
| 2 | Material, labour and overhead | Pools reconcile to sources with residuals explained |
| 3 | BOM and production | Multi-level roll-up passes and circular BOM fails |
| 4 | Actual and standard cost | Golden cases agree at unit and batch level |
| 5 | Close workflow | All 36 decisions recorded, blocked close resumes safely |
| 6 | Budget and variance | Volume-adjusted budget and variance bridge balance |
| 7 | Reduction and profitability | Proposed savings separated from verified realized savings |
| 8 | Pricing and decision support | Reproducible simulations without side effects |
| 9 | Team orchestration | 12 leads and 120 specialists resolve uniquely under A05 and legacy IDs map correctly |
| 10 | MCP, memory and models | Same scoped evidence with model disabled, no cross-client retrieval |
| 11 | Dashboard and reporting | 18 cost views drill through to verified details |
| 12 | Independent release review | A09 recomputes, human authorizes, external status is confirmed or marked blocked |

**Golden case.** With 100 units completed, opening WIP 200, materials 1,200, labour 500, eligible overhead 300 and closing WIP 200, expect completed cost 2,000 and unit cost 20. For an actual 120 kg at 10 versus allowed 110 kg at 9, require price variance 120 adverse and usage variance 90 adverse, totaling 210. Do not add this analytical variance to the already recorded actual cost. A missing overhead driver, zero output or unapproved rate change must block the affected calculation or close.

## 12. Reference material and open dependencies

- [Huisuanzhang accounting software](https://www.huisuanzhang.com/gongju/software.html) and [company workflow announcement](https://www.huisuanzhang.com/news/20480.html) describe the operational reference.
- [HKEX draft business section](https://www1.hkexnews.hk/app/sehk/2025/107166/a122389/sehk25030701315.pdf) provides historical process descriptions, human interventions and service examples. Treat draft metrics as context, not acceptance targets.
- [Tencent ClawPro](https://cloud.tencent.com/document/product/213/129156), [WeCom](https://cloud.tencent.com/document/product/213/129174), [skills](https://cloud.tencent.com/document/product/213/140292), [memory](https://cloud.tencent.com/document/product/213/140334) and [usage](https://cloud.tencent.com/document/product/213/140294) describe vendor capabilities. Confirm supported operations and availability against the deployment account before enabling them.

### Cost and ontology references

- Kingdee [actual cost accounting](https://www.kingdee.com/resources/ai-agent/1517196179110885697), [standard cost estimation](https://www.kingdee.com/resources/ai-agent/1573383717424612161), [cost monitoring](https://www.kingdee.com/resources/ai-agent/1573377356120834689) and [agent catalogue](https://www.kingdee.com/resources/ai-agent). The 36 steps in section 7.4 are a proposed implementation. The exact vendor sequence is undisclosed in the cited descriptions.
- [FIBO](https://github.com/edmcouncil/fibo), [Oxigraph](https://github.com/oxigraph/oxigraph), [Rudof](https://github.com/rudof-project/rudof), [Protégé](https://github.com/protegeproject/protege), [OWL](https://www.w3.org/TR/owl2-overview/) and [SHACL](https://www.w3.org/TR/shacl/). Pin reviewed releases and check distribution terms for imported vocabularies and dependencies.

### Runtime and memory references

- [DeepSeek DSH research prototype](https://github.com/deepseek-ai/dsh-superagent-prototype) and [Gujarati study guide](https://github.com/vrajkher/DSHSuperAgentBook). Verify the selected revision in an isolated development environment.
- [OpenClaw multi-agent routing](https://docs.openclaw.ai/concepts/multi-agent) and [Nous Research Hermes Agent](https://github.com/NousResearch/hermes-agent).
- [Hindsight source and setup](https://github.com/hindsightai/hindsight), [MIT license](https://github.com/hindsightai/hindsight/blob/main/LICENSE), [OpenClaw integration](https://hindsight.vectorize.io/blog/2026/03/06/adding-memory-to-openclaw-with-hindsight) and [Hermes integration](https://hindsight.vectorize.io/blog/2026/08/18/hermes-bot-mode-memory).

Open decisions for live deployment include the first jurisdiction and tax packs, actual ERP version, permitted model providers, data retention requirements, staff authorization matrix and vendor access. These do not block local development with synthetic records.
