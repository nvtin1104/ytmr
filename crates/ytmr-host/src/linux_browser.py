"""Linux desktop services for ytmr-host, controlled over stdin/stdout."""

import json
import os
import sys

from PyQt6.QtCore import QSocketNotifier, QTimer, QUrl
from PyQt6.QtGui import QIcon
from PyQt6.QtWebEngineCore import (QWebEnginePage, QWebEngineProfile,
                                    QWebEngineScript, QWebEngineSettings)
from PyQt6.QtWebEngineWidgets import QWebEngineView
from PyQt6.QtWidgets import QApplication, QMenu, QStyle, QSystemTrayIcon

HOME = "https://music.youtube.com/"
LOGIN = ("https://accounts.google.com/AccountChooser?service=youtube"
         "&continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue"
         "%26app%3Ddesktop%26next%3Dhttps%253A%252F%252Fmusic.youtube.com%252F&hl=")
ORIGIN = "location.origin === 'https://music.youtube.com' && window === top"

# No native object is exposed to a webpage. The host reads events from the
# current main document, checking its origin inside both JS calls (a navigation
# can occur between a URL check in Python and the renderer executing a script).
TRANSPORT = """
const events = [];
const channel = new EventTarget();
window.ymWrap = Object.assign(channel, {
    postMessage(event) { events.push(event); },
    drain() { return JSON.stringify(events.splice(0)); },
    receive(data) { channel.dispatchEvent(new MessageEvent("message", {data})); },
    analyse(context, output) {
        const node = context.createAnalyser();
        node.fftSize = 2048;
        node.smoothingTimeConstant = 0.25;
        output.connect(node);
        const bins = new Float32Array(node.frequencyBinCount);
        this.sample = () => {
            if (context.state !== "running" || document.querySelector("video")?.paused !== false) return;
            node.getFloatFrequencyData(bins);
            const bands = Array.from({length: 48}, (_, i) => {
                const hz = 45 * (13000 / 45) ** (i / 47);
                const bin = hz * node.fftSize / context.sampleRate;
                let peak = -120;
                for (let k = Math.max(1, Math.round(bin * 0.94)); k <= Math.round(bin * 1.06); k++)
                    peak = Math.max(peak, bins[k] ?? -120);
                return Math.round(peak + 3 * Math.max(0, Math.log2(hz / 200)));
            });
            events.push({event: "spectrum", bands});
        };
    }
});
"""


def emit(**data):
    print(json.dumps(data, ensure_ascii=False), flush=True)


class Browser(QWebEngineView):
    def __init__(self, profile, number, bridge):
        super().__init__()
        self.number = number
        self.setWindowTitle("YM Wrap")
        self.resize(1100, 750)
        page = QWebEnginePage(profile, self)
        self.setPage(page)
        page.settings().setAttribute(
            QWebEngineSettings.WebAttribute.PlaybackRequiresUserGesture, False)
        script = QWebEngineScript()
        script.setInjectionPoint(QWebEngineScript.InjectionPoint.DocumentCreation)
        script.setWorldId(QWebEngineScript.ScriptWorldId.MainWorld)
        script.setRunsOnSubFrames(False)
        script.setSourceCode("if (" + ORIGIN + ") {\n" + TRANSPORT + bridge + "\n}")
        page.scripts().insert(script)
        page.renderProcessTerminated.connect(lambda *_: emit(view=number, crashed=True))
        page.loadStarted.connect(lambda: emit(view=number, page={"event": "gone"}))
        self.poll = QTimer(self)
        self.poll.setInterval(100)
        self.poll.timeout.connect(self.read_events)
        self.pending = False
        self.poll.start()

    def read_events(self):
        if self.pending or not self.url().toString().startswith(HOME):
            return
        self.pending = True
        self.page().runJavaScript(
            f"{ORIGIN} && window.ymWrap && (ymWrap.sample?.(), ymWrap.drain())",
            self.receive)

    def receive(self, batch):
        self.pending = False
        if not isinstance(batch, str) or batch == "[]":
            return
        try:
            events = json.loads(batch)
        except ValueError:
            return
        if not isinstance(events, list):
            return
        for event in events:
            if not isinstance(event, dict):
                continue
            if event.get("event") == "state" and isinstance(event.get("state"), dict):
                self.poll.setInterval(40 if event["state"].get("playing") else 100)
            emit(view=self.number, page=event)

    def post(self, message):
        data = json.dumps(message, ensure_ascii=True)
        self.page().runJavaScript(f"{ORIGIN} && window.ymWrap?.receive({data})")

    def present(self, show):
        if show:
            self.showNormal()
            self.raise_()
            self.activateWindow()
        else:
            self.hide()
            # A hidden Chromium page can defer loading media indefinitely.
            self.page().setVisible(True)
        emit(view=self.number, visible=show)

    def closeEvent(self, event):
        event.ignore()
        self.present(False)
        if not self.url().toString().startswith(HOME):
            self.load(QUrl(HOME))


class Desktop:
    def __init__(self, app):
        self.app = app
        self.profile = None
        self.view = None
        icon = QIcon("/usr/share/icons/hicolor/64x64/apps/ym-wrap.png")
        if icon.isNull():
            icon = app.style().standardIcon(QStyle.StandardPixmap.SP_MediaPlay)
        app.setWindowIcon(icon)
        self.tray = QSystemTrayIcon(icon)
        self.menu = QMenu()
        self.items = {}
        for command in ("openWindow", "toggle", "next", "previous",
                        "toggleWidget", "openPage", "quit"):
            if command in ("toggle", "toggleWidget", "quit"):
                self.menu.addSeparator()
            item = self.menu.addAction(command)
            item.triggered.connect(lambda _, cmd=command: emit(cmd=cmd))
            self.items[command] = item
        self.tray.setContextMenu(self.menu)
        self.tray.activated.connect(self.activated)
        self.tray.setToolTip("YM Wrap")
        self.tray.show()

    def activated(self, reason):
        if reason == QSystemTrayIcon.ActivationReason.Trigger:
            emit(cmd="openWindow")

    def close_view(self):
        if self.view:
            self.view.poll.stop()
            self.view.hide()
            self.view.deleteLater()
            self.view = None

    def handle(self, data):
        if "menu" in data:
            for cmd, title in data["menu"].items():
                self.items[cmd].setText(title)
        elif "title" in data:
            self.tray.setToolTip(data["title"])
        elif "open" in data:
            if not self.profile:
                self.profile = QWebEngineProfile("ym-wrap", self.app)
                self.profile.setPersistentStoragePath(data["profile"])
                self.profile.setCachePath(os.path.join(data["profile"], "cache"))
            self.view = Browser(self.profile, data["open"], data["bridge"])
            self.view.page().setVisible(True)
            self.view.load(QUrl(HOME))
        elif "close" in data:
            self.close_view()
        elif "forget" in data:
            self.close_view()
            self.profile.cookieStore().deleteAllCookies()
            self.profile.clearHttpCache()
        elif self.view:
            if "signin" in data:
                self.view.load(QUrl(LOGIN + data["signin"]))
                self.view.present(True)
            elif "show" in data:
                self.view.present(data["show"])
            elif "post" in data:
                self.view.post(data["post"])


def main():
    os.umask(0o077)
    app = QApplication(["ym-wrap"])
    app.setQuitOnLastWindowClosed(False)
    desktop = Desktop(app)
    pending = bytearray()

    def read_commands(*_):
        chunk = os.read(0, 65536)
        if not chunk:
            reader.setEnabled(False)
            desktop.close_view()
            app.quit()
            return
        pending.extend(chunk)
        while b"\n" in pending:
            line, _, rest = pending.partition(b"\n")
            pending[:] = rest
            desktop.handle(json.loads(line))

    reader = QSocketNotifier(0, QSocketNotifier.Type.Read)
    reader.activated.connect(read_commands)
    app.exec()


if __name__ == "__main__":
    main()
