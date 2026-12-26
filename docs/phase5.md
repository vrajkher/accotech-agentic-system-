# Phase 5 local financial checks

Use synthetic data only. GET /v1/forms supplies 15 worksheet definitions, example
inputs, owner and expected ledger control. POST /v1/preview with kind, inputs
and reference. The immutable scoped ledger row must match the control. Fields
are required, monetary values use fixed decimals and rounding uses nearest
even at two decimals. Variance effects are analytical and preserve precision.
Totals always refer to the selected row. A referenced control does not establish
the authenticity of component quantities, policies or tax treatments.

POST /v1/bom accepts a root and a map of item IDs to units, leaf prices or
component lists. See bom_controls for a multi-level example. Convert units
before submission. Cycle, ambiguity and missing unit checks fail closed.

Tax support is limited to a synthetic 2026 fixture. No live filings, external
postings, payroll disbursement or bank reconciliation. The generated coverage
register marks partial handlers separately. Full jurisdiction packs, all
costing methods and the official cost close remain open.
