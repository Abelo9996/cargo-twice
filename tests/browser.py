"""Check the saved Rust report, including native keyboard disclosure."""
from pathlib import Path
import shutil
import sys
from playwright.sync_api import sync_playwright, expect

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("google-chrome"))
    page = browser.new_page(viewport={"width": 1000, "height": 760})
    page.goto(Path("docs/index.html").resolve().as_uri())
    section = page.locator("section").filter(has=page.get_by_role("heading", name="After 2 versions"))
    route = section.locator("details").filter(has=page.get_by_text("0.4.8", exact=True))
    expect(route.locator("li")).to_have_text(["receipt 0.1.0", "serde_json 1.0.64", "itoa 0.4.8"])
    page.screenshot(path=sys.argv[1], full_page=True)
    page.set_viewport_size({"width": 320, "height": 760})
    summary = route.locator("summary")
    summary.focus()
    summary.press("Enter")
    expect(route.locator("ol")).to_be_hidden()
    summary.press("Enter")
    expect(route.locator("ol")).to_be_visible()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.goto(Path("docs/resolved.html").resolve().as_uri())
    expect(page.get_by_text("resolved", exact=True)).to_be_visible()
    remaining = page.locator("section").filter(has=page.get_by_role("heading", name="After 1 version", exact=True))
    expect(remaining.locator("li")).to_have_text(["receipt 0.1.0", "itoa 1.0.15"])
    surviving_version = remaining.locator("summary")
    surviving_version.focus()
    surviving_version.press("Enter")
    expect(remaining.locator("ol")).to_be_hidden()
    surviving_version.press("Enter")
    expect(remaining.locator("ol")).to_be_visible()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    browser.close()
