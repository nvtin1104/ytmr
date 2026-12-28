"""Exercise the real Qt renderer and both directions of the bridge offline."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "crates/ytmr-host/src"))
import linux_browser as qt
from PyQt6 import sip

bridge = (Path(qt.__file__).parent.parent / "js/bridge.js").read_text()
app = qt.QApplication([])
profile = qt.QWebEngineProfile()
view = qt.Browser(profile, 1, bridge)
seen = []
untrusted = False


def collect(**message):
    global untrusted
    page = message.get("page", {})
    kind = page.get("event")
    if kind:
        seen.append(kind)
    if kind == "ready":
        view.post({"id": 101, "cmd": "language", "code": "vi"})
    if kind == "reply" and page.get("id") == 101 and "error" not in page:
        untrusted = True
        view.setHtml("<html></html>", qt.QUrl("https://example.invalid/"))


def loaded(ok):
    if ok and untrusted and view.url().host() == "example.invalid":
        view.page().runJavaScript(
            "typeof window.ymWrap === 'undefined'",
            lambda safe: app.exit(0 if safe else 1))


qt.emit = collect
view.loadFinished.connect(loaded)
view.page().setVisible(True)
view.setHtml("""<!DOCTYPE html><ytmusic-app></ytmusic-app>
<script>window.ytcfg = {get: key => key === 'INNERTUBE_CONTEXT' ? {} : false}</script>""",
             qt.QUrl(qt.HOME))
qt.QTimer.singleShot(15000, lambda: app.exit(1))
status = app.exec()
sip.delete(view)
sip.delete(profile)
if status or "state" not in seen:
    sys.exit(f"Browser bridge check failed: {seen}")
print("Qt renderer, bridge handshake, reply and origin check passed")
