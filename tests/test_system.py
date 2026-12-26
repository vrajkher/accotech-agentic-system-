"""Black-box tests against a temporary database. Never supply real records."""

import json
import os
import shutil
import subprocess
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.request import Request, build_opener, ProxyHandler
from urllib.error import HTTPError, URLError

from ontology.project import project, TRACE
from skills.registry import installed, proposal

BIN = "target/debug/accotech"
BASE = "http://127.0.0.1:7331/"
http = build_opener(ProxyHandler({}))


def api(identity, path, body=None):
    scope, _, token = identity
    data = None if body is None else json.dumps(body).encode()
    req = Request(
        BASE + "v1/" + path,
        data,
        headers={
            "X-Scope": scope,
            "Authorization": "Bearer " + token,
            "Content-Type": "application/json",
        },
    )
    with http.open(req, timeout=5) as reply:
        return json.load(reply)


class TestSystem(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        cls.env = dict(os.environ, ACCOTECH_DB=cls.tmp.name + "/test.db")

        def provision(company, period="2026-03"):
            return json.loads(
                subprocess.check_output(
                    [BIN, "provision", "synthetic", company, period, "INR"], env=cls.env
                )
            )

        cls.op, cls.review, cls.reader = provision("one")
        cls.other = provision("two")[0]
        cls.next_period = provision("one", "2026-04")[0]
        cls.start()

    @classmethod
    def start(cls):
        cls.proc = subprocess.Popen([BIN, "serve"], env=cls.env)
        cls.addClassCleanup(cls.stop)
        for _ in range(100):
            if cls.proc.poll() is not None:
                raise RuntimeError("Server stopped")
            try:
                with http.open(BASE + "health", timeout=1) as reply:
                    if reply.read() == b"ok":
                        return
            except URLError:
                time.sleep(0.05)
        raise RuntimeError("Not ready")

    @classmethod
    def stop(cls):
        cls.proc.terminate()
        cls.proc.wait(timeout=5)

    def test_runtime_restart(self):
        with self.assertRaises(HTTPError):
            api([self.other[0], "", self.op[2]], "profile")
        row = dict(reference="X", source="row/1", amount="1.20", currency="INR")
        with self.assertRaises(HTTPError):
            api(self.reader, "ledger", row)
        api(self.op, "ledger", row)
        plan = json.loads(Path("examples/tasks.json").read_text())
        self.assertTrue(api(self.op, "runs", plan)["created"])
        self.stop()
        self.start()
        self.assertFalse(api(self.op, "runs", plan)["created"])
        result = api(self.op, "runs/synthetic-run/resume", {})
        self.assertEqual(result[0][1], "completed")
        self.assertTrue(json.loads(result[0][3])["verified"])
        self.assertEqual(api(self.other, "runs/synthetic-run"), [])
        self.assertEqual(len(api(self.op, "roles")["roles"]), 301)
        snapshot = api(self.reader, "profile")
        self.assertEqual(len(list(project(snapshot).query(TRACE))), 1)
        self.assertEqual(len(list(project(api(self.other, "profile")).query(TRACE))), 0)
        snapshot["ledger"][0][2] = ""
        with self.assertRaises(ValueError):
            project(snapshot)

    def test_skill_versions(self):
        for version in (1, 2, 1):
            directory = Path(f"skills/source_index/v{version}")
            draft = proposal(directory)
            rev = api(self.op, "memory", dict(action="propose", draft=draft))[
                "revision"
            ]
            review = dict(action="approve", key=draft["key"], revision=rev)
            with self.assertRaises(HTTPError):
                api(self.op, "memory", review)
            api(self.review, "memory", review)
            query = dict(action="recall", query=draft["key"])
            for client in (self.other, self.next_period):
                self.assertEqual(api(client, "memory", query), [])
            facts = api(self.op, "memory", query)
            handler = installed(directory, facts, "2026-03")
            self.assertEqual(
                handler(["b", "a"]), ["b", "a"] if version == 1 else ["a", "b"]
            )
            with self.assertRaises(PermissionError):
                installed(f"skills/source_index/v{3 - version}", facts, "2026-03")
        bad = shutil.copytree(directory, Path(self.tmp.name) / "invalid")
        (bad / "permissions.yaml").write_text("- post_ledger")
        with self.assertRaises(ValueError):
            proposal(bad)

    def test_transport(self):
        calls = []

        class Stub(BaseHTTPRequestHandler):
            def do_POST(self):
                data = json.loads(self.rfile.read(int(self.headers["content-length"])))
                calls.append((self.path, data))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(
                    json.dumps(
                        {
                            "success": True,
                            "bank_id": self.path.split("/")[4],
                            "items_count": 1,
                            "async": False,
                        }
                    ).encode()
                )

            def do_DELETE(self):
                calls.append((self.path, None))
                self.send_response(204)
                self.end_headers()

        with HTTPServer(("127.0.0.1", 0), Stub) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                scope, _, token = self.review
                env = dict(
                    self.env,
                    ACCOTECH_SCOPE=scope,
                    ACCOTECH_TOKEN=token,
                    HINDSIGHT_PORT=str(server.server_port),
                    HINDSIGHT_TOKEN="test",
                )

                def sync():
                    return json.loads(
                        subprocess.check_output([BIN, "sync-one"], env=env)
                    )

                draft = dict(
                    kind="M06",
                    key="mapping",
                    source="ref",
                    ttl_seconds=60,
                    summary="SYNTHETIC Packaging",
                )
                rev = api(self.op, "memory", dict(action="propose", draft=draft))[
                    "revision"
                ]
                api(
                    self.review,
                    "memory",
                    dict(action="approve", key="mapping", revision=rev),
                )
                self.assertTrue(sync())
                self.assertFalse(sync())
                api(
                    self.review,
                    "memory",
                    dict(action="revoke", key="mapping", revision=rev, erase=True),
                )
                self.assertTrue(sync())
                self.assertEqual(calls[0][0], f"/v1/default/banks/{scope}/memories")
                self.assertTrue(
                    calls[1][0].endswith(calls[0][1]["items"][0]["document_id"])
                )
            finally:
                server.shutdown()
                thread.join()

    def test_z_restore(self):
        profile = api(self.reader, "profile")
        audit = api(self.reader, "audit")
        self.stop()
        original = Path(self.env["ACCOTECH_DB"])
        backup = original.with_suffix(".snapshot")
        shutil.copyfile(original, backup)
        restored = original.with_suffix(".restored")
        shutil.copyfile(backup, restored)
        self.env["ACCOTECH_DB"] = str(restored)
        self.start()
        self.assertEqual(api(self.reader, "profile"), profile)
        self.assertEqual(api(self.reader, "audit"), audit)

    def test_y_provider_policy(self):
        calls = []

        class Provider(BaseHTTPRequestHandler):
            def do_POST(self):
                data = json.loads(self.rfile.read(int(self.headers["content-length"])))
                calls.append(data)
                self.send_response(503 if len(calls) == 3 else 200)
                self.end_headers()
                self.wfile.write(
                    json.dumps(
                        {
                            "usage": {"total_tokens": 50},
                            "choices": [
                                {
                                    "finish_reason": "stop",
                                    "message": {
                                        "content": "summary"
                                        if len(calls) == 1
                                        else "post"
                                    },
                                }
                            ],
                        }
                    ).encode()
                )

        with HTTPServer(("127.0.0.1", 0), Provider) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            saved = self.env.copy()
            try:
                self.stop()
                self.env.update(
                    ACCOTECH_LOCAL_PORT=str(server.server_port),
                    ACCOTECH_LOCAL_MODEL="fixture",
                    ACCOTECH_DAILY_TOKENS="1200",
                )
                self.start()
                api(
                    self.other,
                    "ledger",
                    dict(
                        reference="private-code",
                        amount="100",
                        source="secret-row",
                        currency="INR",
                    ),
                )
                g = dict(
                    goal="Show total",
                    provider="local",
                    run_id="goal1",
                    input_refs=["private-code"],
                )
                for invalid in [
                    dict(g, provider="openai"),
                    dict(g, provider="deepseek"),
                    dict(g, input_refs=["missing"]),
                ]:
                    with self.assertRaises(HTTPError):
                        api(self.other, "plan/goal", invalid)
                self.assertEqual(calls, [])
                preview = api(self.other, "plan/goal", g)
                self.assertEqual(preview["usage"]["tokens"], 50)
                self.assertEqual(preview["route"], "local")
                self.assertNotIn("private-code", json.dumps(calls))
                self.assertNotIn("secret-row", json.dumps(calls))
                self.assertEqual(calls[0]["max_tokens"], 64)
                with self.assertRaises(HTTPError):
                    api(self.other, "plan/goal", g)
                for n in (2, 3):
                    preview = api(self.other, "plan/goal", dict(g, run_id=f"goal{n}"))
                    self.assertEqual(preview["route"], "offline fallback")
                    self.assertEqual(preview["intent"], "summary")
                with self.assertRaises(HTTPError):
                    api(self.other, "plan/goal", dict(g, run_id="over"))
                self.assertEqual(len(calls), 3)
                self.assertEqual(api(self.op, "model-usage"), [])
                self.assertEqual(
                    [u["status"] for u in api(self.other, "model-usage")],
                    ["uncertain", "invalid", "classified"],
                )
            finally:
                self.stop()
                self.env.clear()
                self.env.update(saved)
                self.start()
                server.shutdown()
                thread.join()
