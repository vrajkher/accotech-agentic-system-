import io
import json
import os
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

from openpyxl import Workbook
from PIL import Image, ImageDraw, ImageFont
from rdflib import Graph

from ontology.project import TRACE_DOCUMENTS, Store, add_document
from workers.documents import process

CSV = b"invoice,issuer,date,total,currency,net,tax\nA-1,Example,2026-03-15,1180,INR,1000,180\n"
GU = "રસીદ નંબર,વિક્રેતા,તારીખ,કુલ,મુદ્રા\n૨૩,પ્રકાશ,૧૫/૦૩/૨૦૨૬,૧૫૦૦,રૂપિયા\n".encode()


def parse(data, ext):
    return process(data, ext, "demo", "2026-03", "INR")


def workbook(formula=False):
    book = Workbook()
    sheet = book.active
    sheet.title = "Purchases"
    sheet.append(["invoice", "issuer", "date", "total", "currency"])
    sheet.append(
        ["A-1", "Example", "2026-03-15", "=1000+180" if formula else 1180, "INR"]
    )
    b = io.BytesIO()
    book.save(b)
    return b.getvalue()


def text_pdf():
    pdf = b"%PDF-1.4\n"
    stream = b"BT /F1 16 Tf 50 750 Td 24 TL (Invoice: A-1) Tj T* (Supplier: Example) Tj T* (Date: 2026-03-15) Tj T* (Total: 1180) Tj T* (Currency: INR) Tj ET"
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream",
    ]
    offsets = []
    for i, obj in enumerate(objects, 1):
        offsets.append(len(pdf))
        pdf += b"%d 0 obj\n" % i + obj + b"\nendobj\n"
    offset = len(pdf)
    return (
        pdf
        + b"xref\n0 6\n0000000000 65535 f \n"
        + b"".join(b"%010d 00000 n \n" % v for v in offsets)
        + b"trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF" % offset
    )


class DocumentTests(unittest.TestCase):
    def test_validation(self):
        result = parse(GU, "csv")
        row = result["records"][0]
        self.assertEqual(row["kind"], "receipt")
        self.assertEqual(row["values"]["total"], "1500.00")
        self.assertEqual(row["issues"], [])
        self.assertIn(
            "SHACL: issuer",
            parse(CSV.replace(b"Example", b""), "csv")["records"][0]["issues"],
        )
        self.assertFalse(parse(CSV.replace(b"Example", b""), "csv")["conforms"])
        for x, y in [
            (b"03-15", b"04-15"),
            (b"03-15", b"02-31"),
            (b"INR", b"USD"),
            (b"1180", b"1179"),
        ]:
            self.assertTrue(parse(CSV.replace(x, y), "csv")["records"][0]["issues"])
        with self.assertRaises(ValueError):
            parse(workbook(True), "xlsx")
        self.assertEqual(
            parse(workbook(), "xlsx")["records"][0]["evidence"]["total"]["location"],
            "Purchases!D2",
        )
        native = parse(text_pdf(), "pdf")["records"][0]
        self.assertEqual(native["issues"], [])
        self.assertEqual(native["evidence"]["total"]["location"], "Page 1, line 4")
        self.assertIsNone(native["confidence"])

    @unittest.skipUnless(
        os.getenv("ACCOTECH_TEST_OCR"), "Enable OCR fixtures with ACCOTECH_TEST_OCR=1"
    )
    def test_ocr(self):
        for lang, lines in [
            (
                "gu",
                [
                    "બિલ નંબર: ૧૨૩",
                    "વિક્રેતા: પ્રકાશ",
                    "તારીખ: ૧૫/૦૩/૨૦૨૬",
                    "મુદ્રા: રૂપિયા",
                    "કુલ: ૧૫૦૦",
                ],
            ),
            (
                "en",
                [
                    "Invoice: 123",
                    "Supplier: Example",
                    "Date: 2026-03-15",
                    "Currency: INR",
                    "Total: 1500",
                ],
            ),
        ]:
            image = Image.new("RGB", (1500, 800), "white")
            d = ImageDraw.Draw(image)
            font = ImageFont.truetype(
                str(
                    next(Path("/usr/share/fonts").rglob("NotoSansGujarati-Regular.ttf"))
                )
                if lang == "gu"
                else "DejaVuSans.ttf",
                72,
            )
            for i, line in enumerate(lines):
                d.text((60, 60 + i * 130), line, fill="black", font=font)
            data = io.BytesIO()
            ext = "PNG" if lang == "gu" else "PDF"
            image.save(data, ext, resolution=216)
            result = parse(data.getvalue(), ext.lower())["records"][0]
            self.assertGreater(result["confidence"], 70)
            self.assertEqual(result["values"]["total"], "1500.00")
            self.assertEqual(result["issues"], [])

    def test_upload_and_publish(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = dict(os.environ, ACCOTECH_DB=tmp + "/test.db")

            def provision(company):
                return json.loads(
                    subprocess.check_output(
                        [
                            "target/debug/accotech",
                            "provision",
                            "synthetic",
                            company,
                            "2026-03",
                            "INR",
                        ],
                        env=env,
                    )
                )

            op, review, reader = provision("one")
            other = provision("two")[0]
            proc = subprocess.Popen(["target/debug/accotech", "serve"], env=env)

            def call(c, path="", body=None, raw=False, endpoint="documents"):
                scope, _, secret = c
                if isinstance(body, dict):
                    body = json.dumps(body).encode()
                req = Request(
                    "http://127.0.0.1:7331/v1/" + endpoint + path,
                    body,
                    headers={
                        "X-Scope": scope,
                        "Authorization": "Bearer " + secret,
                        "Content-Type": "application/json",
                    },
                )
                with urlopen(req, timeout=75) as response:
                    return response.read() if raw else json.load(response)

            try:
                for _ in range(100):
                    try:
                        call(op)
                        break
                    except URLError:
                        time.sleep(0.05)
                self.assertIsNone(proc.poll())
                with self.assertRaises(HTTPError):
                    call(reader, "?name=test.csv", CSV)
                path = "/" + call(op, "?name=" + quote("બિલ.csv"), CSV)["id"]
                self.assertTrue(call(op, "?name=copy.csv", CSV)["duplicate"])
                self.assertEqual(call(other), [])
                with self.assertRaises(HTTPError):
                    call(other, path + "/original", raw=True)
                self.assertEqual(call(review, path + "/original", raw=True), CSV)
                with self.assertRaises(HTTPError):
                    call(op, path + "/graph", raw=True)
                verdict = {
                    "approve": True,
                    "note": "",
                    "fingerprint": call(review, path)["fingerprint"],
                }
                with self.assertRaises(HTTPError):
                    call(op, path, verdict)
                with self.assertRaises(HTTPError):
                    call(review, path, dict(verdict, fingerprint="wrong"))

                def journal(c, suffix="", body=None):
                    return call(c, suffix, body, endpoint="journals")

                coding = {
                    "document": path[1:],
                    "item": 0,
                    "category": "goods",
                    "rate": 18,
                    "treatment": "intra",
                }
                with self.assertRaises(HTTPError):
                    journal(op, "", coding)
                call(review, path, verdict)
                self.assertEqual(journal(op)["invoices"][0]["values"]["invoice"], "A-1")
                for actor, changed in [
                    (other, {}),
                    (reader, {}),
                    (review, {}),
                    (op, {"rate": 5}),
                    (op, {"item": 1}),
                    (op, {"total": 100}),
                    (op, {"category": "misc"}),
                ]:
                    with self.assertRaises(HTTPError):
                        journal(actor, "", {**coding, **changed})
                draft = journal(op, "/preview", coding)
                self.assertEqual(
                    [line["amount"] for line in draft["lines"]],
                    ["1000.00", "90.00", "90.00", "1180.00"],
                )
                self.assertEqual(draft["lines"][-1]["side"], "credit")
                first = "/" + journal(op, "", coding)["id"]
                with self.assertRaises(HTTPError):
                    journal(op, "", coding)
                self.assertEqual(journal(other)["entries"], [])
                self.assertEqual(journal(reader)["invoices"], [])
                decision = {
                    "fingerprint": journal(review)["entries"][0]["fingerprint"],
                    "approve": False,
                    "note": "",
                }
                with self.assertRaises(HTTPError):
                    journal(review, first, decision)
                journal(review, first, {**decision, "note": "Services, not goods"})
                second = "/" + journal(op, "", {**coding, "category": "services"})["id"]
                decision["approve"] = True
                with self.assertRaises(HTTPError):
                    journal(review, second, decision)
                decision["fingerprint"] = journal(review)["entries"][0]["fingerprint"]
                with self.assertRaises(HTTPError):
                    journal(op, second, decision)
                journal(review, second, decision)
                with self.assertRaises(HTTPError):
                    journal(review, second, decision)
                with self.assertRaises(HTTPError):
                    journal(op, "", coding)
                self.assertEqual(
                    [x["state"] for x in journal(reader)["entries"]],
                    ["approved", "rejected"],
                )
                graph = Graph().parse(
                    data=call(reader, path + "/graph", raw=True), format="nt"
                )
                store = Store()
                payload = graph.serialize(format="nt")
                with self.assertRaises(ValueError):
                    add_document(store, other[0], path[1:], payload)
                self.assertEqual(len(store), 0)
                add_document(store, op[0], path[1:], payload)
                rows = list(store.query(TRACE_DOCUMENTS))
                self.assertEqual(len(rows), 1)
                self.assertEqual(rows[0]["number"].value, "A-1")
                self.assertIn("D2", rows[0]["location"].value)
                self.assertEqual(len(graph), call(reader, path)["data"]["triples"])
                self.assertEqual(call(other, "?name=same.csv", CSV)["state"], "pending")
                duplicate = call(op, "?name=copy.xlsx", workbook())
                self.assertEqual(duplicate["state"], "blocked")
                dup_path = "/" + duplicate["id"]
                with self.assertRaises(HTTPError):
                    call(
                        review,
                        dup_path,
                        dict(
                            verdict, fingerprint=call(review, dup_path)["fingerprint"]
                        ),
                    )
                with self.assertRaises(HTTPError):
                    call(op, "?name=bad.pdf", b"not a pdf")
                self.assertEqual(len(call(op)), 2)
                sales = b"invoice,issuer,buyer,date,net,tax,total,currency,gst rate\nS-1,one,Example,2026-03-22,300,15,315,INR,5%\nS-2,one,Other,2026-03-23,300,0,300,INR,0\n"
                sale = call(op, "?name=sale.csv", sales)["id"]
                call(
                    review,
                    "/" + sale,
                    {**verdict, "fingerprint": call(review, "/" + sale)["fingerprint"]},
                )
                sale_code = {
                    **coding,
                    "document": sale,
                    "rate": 5,
                    "treatment": "inter",
                }
                result = journal(op, "/preview", sale_code)
                self.assertEqual(result["party"], "Example")
                self.assertEqual(
                    result["lines"][1],
                    {"side": "credit", "ledger": "Output IGST", "amount": "15.00"},
                )
                self.assertEqual(result["lines"][2]["side"], "debit")
                exempt = {**sale_code, "item": 1, "rate": 0, "treatment": "none"}
                self.assertEqual(len(journal(op, "/preview", exempt)["lines"]), 2)
                journal(op, "", sale_code)
                journal(op, "", exempt)
            finally:
                proc.terminate()
                proc.wait(5)
