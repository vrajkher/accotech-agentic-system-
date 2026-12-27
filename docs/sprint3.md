# Sprint 3 • Document intake and review

Use synthetic files only. The operator can import a file under **Documents**.
For the default March 2026 workspace, save this example as UTF-8 demo.csv.

```csv
invoice,issuer,date,total,currency,net,tax
A-1,Example,2026-03-15,1180,INR,1000,180
```

Open the file as a separate reviewer. Compare the original with each field,
its normalized value and its cell or extracted page line. Check the issuer and
number carefully even when OCR confidence is high. Approve the graph or reject
the file with a reason. Approval makes the N-Triples export available in the
same scope. It creates no journal entry or external action.

## Formats and limits

- One invoice or receipt per row in UTF-8 CSV or XLSX. Use receipt instead of
  invoice for a receipt number. Keep identifiers as text to retain leading zeros.
  The first row contains headers. Unknown columns are ignored. Formula and
  error cells are refused. Maximum 8 worksheets, 64 columns, 100 records total.
- For PDF (up to 12 pages), PNG or JPEG, use one document per page with
  labelled lines such as `Invoice: A-1`, `Issuer: Example`, `Date: 2026-03-15`,
  `Currency: INR` and `Total: 1180`. Gujarati examples include બિલ નંબર,
  વિક્રેતા, તારીખ, મુદ્રા and કુલ. The worker normalizes Gujarati digits.
  Image-only pages use OCR. A PDF with a partial text layer can require manual
  conversion to an image. Arbitrary layouts and line items remain open.
- Maximum 8,000,000 bytes per upload. Dates use YYYY-MM-DD, DD/MM/YYYY
  or DD-MM-YYYY. Amounts are nonnegative with at most two decimal places.
  Include both net and tax or neither. Currency and month must match the profile.
- Classification follows the recognized number label. The OCR score is the
  page mean of recognized word confidences, with a review block below 70.
  It does not measure classification accuracy. One failed record blocks the file.

## Local setup

Run the README setup from the repository root. ACCOTECH_PYTHON can point
to the Python 3.12 interpreter with requirements.txt installed. The Windows
installer includes a standalone document worker. To process images and scans,
install Tesseract 5 separately with **eng** and **guj** trained data. Set PATH
or ACCOTECH_TESSERACT to locate the executable and TESSDATA_PREFIX to the
model directory if needed. Restart the service after changing its environment.
Check both language codes appear in `tesseract --list-langs`.

On Ubuntu, install tesseract-ocr-eng, tesseract-ocr-guj, fonts-noto-core
and fonts-dejavu-core. Stop the service before running the integration tests.

```sh
ACCOTECH_TEST_OCR=1 OMP_THREAD_LIMIT=1 python -m unittest discover -s tests -p test_documents.py -v
```

## Evidence and access

POST /v1/documents?name=demo.csv accepts raw bytes from a synthetic operator.
GET /v1/documents lists the scope. Append /{id} for extraction and fingerprint,
then /original or /graph to download. POST to /{id} as reviewer with
`fingerprint`, `approve` and `note`. All routes require the same scope and bearer
headers as the profile. Imports, downloads and decisions enter the audit log.

A repeated SHA-256 returns the existing file. The same document type, normalized
issuer and number within a company and period conflict with pending or approved
records, even across formats. Rejection releases the reserved identities.
Existing blocked files keep their original result. Submit a corrected file
with changed content. No fuzzy or cross-period duplicate checks are included.

SQLite holds originals, extracted evidence and graphs locally. Protect the
database and backups. This worker runs under the service account without a
separate OS sandbox. Use only trusted synthetic inputs.

With the server running and ACCOTECH_SCOPE and ACCOTECH_TOKEN set, run
`python ontology/project.py`. It reads the authenticated profile and approved
graphs, checks scope, source hashes and SHACL shapes, and queries ledger
sources and document totals in a temporary Oxigraph store. Graph reads are
audited. The vocabulary references selected contract, currency and monetary
amount classes from [FIBO master_2026Q3](https://github.com/edmcouncil/fibo/tree/2d73435a4419b66b7c9f44cb9763e35fe8ac7890)
and the OMG Commons Party class. It does not load the complete FIBO model.
