# Sprint 4 • Invoice journals

Use synthetic INR credit invoices only. An approval records a local accounting
decision. It does not post to the ledger, issue an invoice, file GST or send data
to an external accounting system. Bank reconciliation remains excluded.

## Walkthrough

1. Sign in as operator for company `one`, March 2026. Import
   [the example CSV](../examples/invoices.csv) in Documents.
2. Have a reviewer check both invoices against the original and approve the graph.
   Include net and tax even for zero tax. Supply the buyer for sales. Return
   incorrect files before approval. Approved sources are immutable and retain
   their duplicate keys. Older extractions lack the new buyer and rate fields.
3. As operator, open Journals and select P-100. Choose Goods, CGST + SGST,
   and 18%. Select **Check journal**. Expect debits of ₹1,000 to Inventory,
   ₹90 to Input CGST and ₹90 to Input SGST, with a ₹1,180 payable credit.
   Request journal review.
4. Select S-100, Services, IGST and 5%. Expect a ₹315 receivable debit and
   credits of ₹300 to Service revenue and ₹15 to Output IGST. Submit the draft.
5. As reviewer, compare the accounts and each field's location in Invoice
   evidence. Verify party, supply location, rate and input credit eligibility.
   Approve and export the JSON, or return with a reason. A returned invoice
   becomes available for recoding. The earlier decision stays in the register.

## Rules and limits

The issuer must match the workspace company identifier for a sale, ignoring
ASCII case. Any other issuer is treated as a supplier. When a purchase includes
a buyer, it must match the company. Check omitted buyer and company aliases
manually. The operator selects goods, services or purchased equipment. These
map to fixed local accounts. Custom charts and item-level coding remain open.

The selected percentage must match the source GST rate when supplied. Use
whole percentages such as 18 or 18%, including in spreadsheets. The synthetic
fixture supports 0, 3, 5, 12, 18, 28 and 40. It checks arithmetic only.
For interstate supply, calculate IGST on net. For intrastate supply, split the
rate in half and round each component to paise, ties away from zero.
The component sum must match tax exactly, and net plus tax must equal total.
Mixed rates, cess, reverse charge, GSTIN validation, tax law determination,
ineligible input tax, credit notes and cash invoices are outside this workflow.

## API and controls

GET /v1/journals returns scoped invoices and journal history. POST the
following fields to /v1/journals/preview to check a draft and /v1/journals to
request review. Use the document SHA-256 and zero-based record index.

```json
{"document":"<sha256>","item":0,"category":"goods","treatment":"intra","rate":18}
```

Treatments are intra, inter or none. Categories are goods, services or equipment.
The server reads amounts directly from approved evidence. A unique index
permits one pending or approved draft per source record. POST to
/v1/journals/{id} with fingerprint, approve and note as a separate reviewer.
Approval verifies the original, extraction, graph and draft fingerprint, then
recomputes the lines inside the decision transaction. Requests and decisions
appear in Audit trail. Export uses the reviewed register data in the browser.
