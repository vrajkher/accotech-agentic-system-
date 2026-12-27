"""Exercise the built dashboard with disposable identities in isolated Chromium."""

import os
import json
import shutil
import tempfile
import subprocess
import time
from urllib.request import urlopen
from playwright.sync_api import sync_playwright

BIN = "target/debug/accotech"
url = "http://127.0.0.1:7331/"
with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    env = dict(os.environ, ACCOTECH_DB=tmp + "/ui.db")
    op, reviewer, _ = json.loads(
        subprocess.check_output(
            [BIN, "provision", "synthetic", "one", "2026-03", "INR"], env=env
        )
    )
    server = subprocess.Popen([BIN, "serve"], env=env)
    try:
        for _ in range(50):
            try:
                with urlopen(url + "health", timeout=1) as resp:
                    if resp.read() == b"ok":
                        break
            except OSError:
                time.sleep(0.1)
        assert server.poll() is None
        browser = pw.chromium.launch(
            executable_path=shutil.which("chromium"), args=["--no-sandbox"]
        )
        page = browser.new_page(viewport={"width": 1280, "height": 850})
        page.set_default_timeout(4500)
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        def click(name):
            page.get_by_role("button", name=name, exact=True).first.click()

        def login(c):
            page.locator("[name=scope]").fill(c[0])
            page.locator("[name=token]").fill(c[2])
            click("Open workspace")
            page.get_by_role("heading", name="Overview").wait_for()

        page.goto(url)
        login(op)
        click("Documents")
        page.locator("input[type=file]").set_input_files(
            {
                "name": "demo.csv",
                "mimeType": "text/csv",
                "buffer": b"invoice,issuer,date,total,currency,net,tax\nA-1,Example,2026-03-15,1180,INR,1000,180\n",
            }
        )
        page.get_by_text("1180.00", exact=False).wait_for(timeout=30000)
        assert page.get_by_role("button", name="Approve graph").count() == 0
        click("Channel replies")
        page.get_by_text("No channel requests yet.", exact=False).wait_for()
        click("Source ledger")
        for key, v in dict(
            reference="factory", amount="2000", source="plant/1"
        ).items():
            page.locator(f"[name={key}]").fill(v)
        click("Add immutable row")
        page.get_by_text("Source added.").wait_for()
        click("Task runner")
        page.get_by_role("checkbox", name="factory · 2000").check()
        click("Preview plan")
        page.get_by_text("A09", exact=True).wait_for()
        click("Submit and run")
        page.get_by_text("Rows to review · 0").wait_for()
        click("Worksheets")
        page.locator("select").nth(1).select_option("factory")
        click("Check worksheet")
        page.get_by_text("Unit cost", exact=True).wait_for()
        click("Request review")
        page.get_by_text("factory · pending").wait_for()
        click("Sign out")
        login(reviewer)
        page.locator("button.record").first.click()
        click("Approve local report")
        with page.expect_download() as result:
            click("Export JSON")
        report = json.loads(result.value.path().read_text())
        assert (
            report["receipt"]
            and report["payload"]["report"]["findings"]["unit_cost"] == "20"
        )
        click("Documents")
        page.get_by_role("button", name="demo.csv").click()
        click("Approve graph")
        with page.expect_download() as graph:
            click("Export graph")
        assert b"urn:accotech:v1:Invoice" in graph.value.path().read_bytes()
        click("Sign out")
        login(op)
        click("Journals")
        page.get_by_role("button", name="A-1").click()
        page.get_by_label("GST treatment").select_option("intra")
        page.get_by_label("Combined rate").select_option("18")
        click("Check journal")
        page.get_by_text("Input CGST").wait_for()
        click("Request journal review")
        page.get_by_role("heading", name="Pending").wait_for()
        click("Sign out")
        login(reviewer)
        click("Journals")
        page.get_by_role("button", name="A-1").click()
        click("Approve journal")
        with page.expect_download() as result:
            click("Export journal")
        journal = json.loads(result.value.path().read_text())
        assert (
            journal["state"] == "approved" and journal["reviewer"] != journal["author"]
        )
        assert journal["payload"]["lines"][-1] == {
            "ledger": "Accounts payable",
            "side": "credit",
            "amount": "1180.00",
        }
        click("Overview")
        page.set_viewport_size({"width": 390, "height": 844})
        click("ગુજરાતી")
        page.get_by_role("heading", name="ઝાંખી").wait_for()
        assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
        assert not errors, errors
        print("Browser test passed")
        browser.close()
    finally:
        server.terminate()
        server.wait(timeout=5)
