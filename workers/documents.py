"""Single job per process. Read file bytes on stdin and emit a proposed evidence graph."""

import csv
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import unicodedata
import zipfile
from contextlib import closing
from datetime import datetime
from decimal import Decimal
from pathlib import Path
from urllib.parse import quote

from PIL import Image
from pyshacl import validate
from rdflib import RDF, XSD, Graph, Literal, Namespace, URIRef
from rdflib.namespace import SH

ROOT = (
    Path(__file__).resolve().parent.parent / "ontology"
    if not getattr(sys, "frozen", False)
    else Path(sys._MEIPASS) / "ontology"
)
A = Namespace("urn:accotech:v1:")
Image.MAX_IMAGE_PIXELS = 16000000
LABELS = {
    "buyer": ["buyer", "customer", "bill to", "ખરીદનાર", "ગ્રાહક"],
    "rate": ["gst rate", "gst rate %", "tax rate", "જીએસટી દર"],
    "invoice": [
        "invoice",
        "invoice number",
        "invoice no",
        "invoice id",
        "tax invoice",
        "બિલ",
        "બિલ નંબર",
        "ઇન્વોઇસ",
        "ઇન્વોઇસ નંબર",
        "ચલણ નંબર",
    ],
    "receipt": [
        "receipt",
        "receipt no",
        "receipt number",
        "રસીદ",
        "રસીદ નંબર",
        "પાવતી નંબર",
    ],
    "issuer": [
        "issuer",
        "vendor",
        "supplier",
        "seller",
        "વિક્રેતા",
        "સપ્લાયર",
        "વેચનાર",
        "પુરવઠાકર્તા",
    ],
    "date": ["date", "invoice date", "receipt date", "તારીખ", "બિલ તારીખ"],
    "total": ["total", "total amount", "grand total", "કુલ", "કુલ રકમ", "કુલ રકમ રૂપિયા"],
    "currency": ["currency", "ચલણ", "મુદ્રા"],
    "net": ["net", "subtotal", "કર પહેલાં"],
    "tax": ["tax", "gst", "કર", "જીએસટી"],
}


def norm(s):
    return (
        unicodedata.normalize("NFC", str(s))
        .translate(str.maketrans("૦૧૨૩૪૫૬૭૮૯", "0123456789"))
        .strip()
    )


def key(s):
    return " ".join(norm(s).casefold().strip(" .:#").replace("_", " ").split())


ALIASES = {key(v): name for name, variants in LABELS.items() for v in variants}


def require(ok):
    if not ok:
        raise ValueError("unsupported or excessive input")


def spreadsheet(data, kind):
    if kind == "csv":
        yield (
            "CSV",
            csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True),
        )
        return
    from openpyxl import load_workbook

    with zipfile.ZipFile(io.BytesIO(data)) as z:
        require(
            len(z.infolist()) <= 256
            and sum(f.file_size for f in z.infolist()) <= 24000000
        )
        require(
            not any(f.filename.lower().endswith("vbaproject.bin") for f in z.infolist())
        )
    book = load_workbook(
        io.BytesIO(data), read_only=True, data_only=False, keep_links=False
    )
    try:
        require(len(book.worksheets) <= 8)
        for sheet in book.worksheets:
            require((sheet.max_column or 0) <= 64 and (sheet.max_row or 0) <= 101)

            def rows(sheet):
                for row in sheet.iter_rows():
                    require(all(c.data_type not in ("f", "e") for c in row))
                    yield [c.value if c.value is not None else "" for c in row]

            yield sheet.title, rows(sheet)
    finally:
        book.close()


def tables(data, kind):
    from openpyxl.utils import get_column_letter

    records = []
    for sheet, rows in spreadsheet(data, kind):
        header = next(rows, [])
        require(len(header) <= 64)
        names = [ALIASES.get(key(k)) for k in header]
        known = [n for n in names if n]
        require(known and len(known) == len(set(known)))
        for index, row in enumerate(rows, 2):
            require(index <= 101 and len(row) <= len(header))
            if not any(str(v).strip() for v in row):
                continue
            fields = {}
            for col, (name, v) in enumerate(zip(names, row), 1):
                if not name or not str(v).strip():
                    continue
                if isinstance(v, datetime):
                    v = v.date()
                require(len(str(v)) <= 512)
                fields[name] = {
                    "raw": str(v),
                    "location": f"{sheet}!{get_column_letter(col)}{index}",
                }
            records.append((fields, [], None))
            require(len(records) <= 100)
    return records


def ocr(image):
    require(image.width * image.height <= 16000000)
    buf = io.BytesIO()
    image.convert("RGB").save(buf, "PNG")
    args = [
        os.getenv("ACCOTECH_TESSERACT", "tesseract"),
        "stdin",
        "stdout",
        "-l",
        "eng+guj",
        "--psm",
        "6",
        "-c",
        "tessedit_create_tsv=1",
    ]
    try:
        languages = (
            subprocess.run(
                [args[0], "--list-langs"], capture_output=True, timeout=5, check=True
            )
            .stdout.decode()
            .splitlines()
        )
        if not {"eng", "guj"}.issubset(languages):
            raise FileNotFoundError()
        result = subprocess.run(
            args, input=buf.getvalue(), capture_output=True, timeout=18, check=True
        )
    except (OSError, subprocess.SubprocessError) as error:
        raise RuntimeError("ocr_unavailable") from error
    lines = {}
    scores = []
    for line in result.stdout.decode().splitlines()[1:]:
        cols = line.split("\t", 11)
        if len(cols) == 12 and cols[11].strip() and float(cols[10]) >= 0:
            lines.setdefault(tuple(cols[1:5]), []).append(cols[11])
            scores.append(float(cols[10]))
    return [" ".join(row) for row in lines.values()], round(
        sum(scores) / len(scores), 1
    ) if scores else 0


def pages(data, kind):
    if kind != "pdf":
        with Image.open(io.BytesIO(data)) as img:
            require(img.format in ["JPEG", "PNG"] and getattr(img, "n_frames", 1) == 1)
            yield ocr(img)
        return
    import pypdfium2 as pdf

    doc = pdf.PdfDocument(data)
    try:
        require(1 <= len(doc) <= 12)
        for page in doc:
            try:
                width, height = page.get_size()
                require(0 < width <= 3000 and 0 < height <= 3000)
                with closing(page.get_textpage()) as text:
                    require(text.count_chars() <= 50000)
                    raw = text.get_text_bounded().strip()
                if len(raw) >= 8:
                    yield raw.splitlines(), None
                else:
                    scale = min(3, 3000 / max(width, height))
                    yield ocr(page.render(scale=scale).to_pil())
            finally:
                page.close()
    finally:
        doc.close()


def printed(data, kind):
    out = []
    for page, (lines, score) in enumerate(pages(data, kind), 1):
        fields = {}
        issues = []
        require(sum(map(len, lines)) <= 50000)
        for n, line in enumerate(lines, 1):
            match = re.match(r"^\s*(.{1,50}?)\s*[:：]\s*(.+?)\s*$", line)
            if not match:
                continue
            name = ALIASES.get(key(match[1]))
            if not name:
                continue
            if name in fields:
                issues.append("conflicting " + name)
            else:
                fields[name] = {"raw": match[2], "location": f"Page {page}, line {n}"}
        if score is not None and score < 70:
            issues.append("low OCR confidence")
        out.append((fields, issues, score))
    return out


def parse_date(s):
    for fmt in ("%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y"):
        try:
            return datetime.strptime(s, fmt).date().isoformat()
        except ValueError:
            pass
    raise ValueError("date")


def money(s):
    require(
        re.fullmatch(
            r"(?:\d{1,15}|\d{1,3}(?:,\d{3})+|\d{1,2}(?:,\d{2})+,\d{3})(?:\.\d{1,2})?", s
        )
    )
    v = Decimal(s.replace(",", ""))
    require(v < 10**15)
    return format(v, ".2f")


def process(data, kind, scope, period, currency):
    require(0 < len(data) <= 8000000)
    rows = tables(data, kind) if kind in ("csv", "xlsx") else printed(data, kind)
    require(0 < len(rows) <= 100)
    graph = Graph()
    records = []
    filehash = hashlib.sha256(data).hexdigest()
    prefix = "urn:accotech:scope:" + scope + ":"
    for i, (fields, issues, score) in enumerate(rows, 1):
        values = {k: norm(v["raw"]) for k, v in fields.items()}
        types = [t for t in ["invoice", "receipt"] if t in values]
        category = types[0] if len(types) == 1 else "unknown"
        if category == "unknown":
            issues.append("missing or ambiguous document number")
        if values.get("currency") in ("રૂપિયા", "₹"):
            values["currency"] = "INR"
        if values.get("currency", "").upper() != currency:
            issues.append("missing or different currency")
        if "currency" in values:
            values["currency"] = values["currency"].upper()
        try:
            values["date"] = parse_date(values.get("date", ""))
            if values["date"][:7] != period:
                issues.append("different accounting period")
        except ValueError:
            values.pop("date", None)
            issues.append("missing or invalid date")
        for k in ("total", "tax", "net"):
            if k in values:
                try:
                    values[k] = money(values[k])
                except ValueError:
                    values.pop(k)
                    issues.append("invalid " + k)
        if ("net" in fields or "tax" in fields) and (
            not {"net", "tax", "total"}.issubset(values)
            or Decimal(values["net"]) + Decimal(values["tax"])
            != Decimal(values["total"])
        ):
            issues.append("net and tax do not match total")
        number = values.get(category, "")
        issuer = values.get("issuer", "")
        identity = (
            hashlib.sha256(
                json.dumps([category, key(issuer), key(number)]).encode()
            ).hexdigest()
            if key(issuer) and key(number)
            else None
        )
        node = URIRef(f"{prefix}{filehash}:{i}")
        graph.add(
            (
                node,
                RDF.type,
                A.Receipt
                if category == "receipt"
                else A.Invoice
                if category == "invoice"
                else A.Unclassified,
            )
        )
        if issuer:
            party = URIRef(prefix + "vendor:" + quote(key(issuer), safe=""))
            graph.add((party, RDF.type, A.Vendor))
            graph.add((node, A.issuer, party))
        if number:
            graph.add((node, A.number, Literal(number)))
        if "date" in values:
            graph.add((node, A.issueDate, Literal(values["date"], datatype=XSD.date)))
        amt = URIRef(str(node) + ":total")
        graph.add((node, A.total, amt))
        graph.add((amt, RDF.type, A.DocumentAmount))
        if "total" in values:
            graph.add((amt, A.amount, Literal(values["total"], datatype=XSD.decimal)))
        if "currency" in values:
            graph.add((amt, A.currency, Literal(values["currency"])))
        for k, f in fields.items():
            source = URIRef(f"{node}:source:{k}")
            graph.add((source, RDF.type, A.Source))
            graph.add((node, A.source, source))
            graph.add((source, A.location, Literal(f["location"])))
            graph.add((source, A.fileHash, Literal(filehash)))
            graph.add((source, A.field, Literal(k)))
            graph.add((source, A.rawValue, Literal(f["raw"])))
        records.append(
            {
                "id": str(node),
                "kind": category,
                "values": values,
                "evidence": fields,
                "issues": issues,
                "confidence": score,
                "identity": identity,
            }
        )
    ok, report, _ = validate(graph, shacl_graph=str(ROOT / "documents.ttl"))
    if not ok:
        for result in report.subjects(RDF.type, SH.ValidationResult):
            node = str(report.value(result, SH.focusNode))
            name = str(report.value(result, SH.resultPath)).split(":")[-1]
            for record in records:
                if node == record["id"] or node.startswith(record["id"] + ":"):
                    record["issues"].append("SHACL: " + name)
    return {
        "version": "A01-2",
        "records": records,
        "conforms": bool(ok),
        "triples": len(graph),
        "rdf": graph.serialize(format="nt"),
    }


if __name__ == "__main__":
    try:
        result = process(sys.stdin.buffer.read(8000001), *sys.argv[1:])
        payload = json.dumps(result, ensure_ascii=True)
        require(len(payload) < 4000000)
        print(payload)
    except RuntimeError as ex:
        sys.exit(3 if str(ex) == "ocr_unavailable" else 2)
    except Exception:  # noqa: BLE001 - never include source data in diagnostics
        sys.exit(2)
