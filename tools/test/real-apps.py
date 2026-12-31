"""Cleans the caches of real apps with the real PhClean engine and checks that the apps lose nothing else.

Only for throwaway computers: it uses the real folders of the user and the real Trash.
Python, because the rule for npm waits until no "node" runs, and this test must not be the one that runs.

For a browser: open a page that stores a cookie, local storage, a database and 12 large pictures. Close it. Clean.
Everything outside the cache folders must be byte for byte the same. Open it again: it must still know the cookie, the
storage and the database, and must ask for the pictures again, which proves that the cache was really gone.

Usage: real-apps.py <bridge, built with --release> [name ...]
"""

import hashlib
import http.server
import json
import os
import pathlib
import shutil
import socketserver
import struct
import subprocess
import sys
import tempfile
import threading
import time
import zlib

WINDOWS, MAC = sys.platform == "win32", sys.platform == "darwin"
LINUX = not WINDOWS and not MAC
HOME = pathlib.Path.home()
SYSTEM = "win" if WINDOWS else "mac" if MAC else "linux"
PICTURES = 12

if os.environ.get("GITHUB_ACTIONS") != "true" or os.environ.get("PHCLEAN_THROWAWAY") != "true":
    sys.exit("Only for throwaway computers.")


class Failed(Exception):
    pass


class Missing(Exception):
    """The app is not on this computer, or does not start here. Reported, but no failure of PhClean."""


def need(good, why):
    if not good:
        raise Failed(why)


# --- PhClean ---------------------------------------------------------------------------------------------------------


class PhClean:
    def __init__(self, program):
        self.p = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8")

    def ask(self, name, may_fail=False, **args):
        self.p.stdin.write(json.dumps({"name": name, "args": args or None}) + "\n")
        self.p.stdin.flush()
        line = self.p.stdout.readline()
        need(line, f"PhClean ended during {name}")
        answer = json.loads(line)
        if may_fail:
            return answer
        need("err" not in answer, f"{name}: {answer.get('err')}")
        return answer["ok"]

    def wait(self):
        for _ in range(1200):
            job = self.ask("get_job")
            if job["state"] in ("done", "stopped", "failed"):
                need(job["state"] == "done", f"the job ended with {job}")
                return job
            time.sleep(0.1)
        raise Failed("the job did not end")

    def row(self, rule):
        self.ask("start_scan", kind="quick", groups=["temporary", "caches", "developer"])
        self.wait()
        found = self.ask("get_candidates")
        return found["scan"], next((r for r in found["rows"] if r["rule"] == rule), None)

    def clean(self, rule, method="trash", folder=None):
        scan, row = self.row(rule)
        need(row, f"{rule} found nothing")
        need(not row["locked"], f"{rule} is locked: {row['locked']}")
        need(row["files"] > 0, f"{rule} found no files: {row}")
        # A virus scanner can have a new file open for a moment. PhClean then rightly leaves it alone.
        for _ in range(10):
            plan = self.ask("create_plan", scan=scan, tool="rules", rows=[row["id"]], method=method)
            if not plan["refused"]:
                break
            print(f"{rule}: left alone for now: {plan['refused']}", flush=True)
            time.sleep(2)
        need(plan["files"] > 0, f"nothing is allowed: {plan}")
        need(not plan["refused"], f"some files stayed in use: {plan['refused']}. {fresh(folder) if folder else ''}")
        self.ask("execute_plan", plan=plan["id"])
        run = self.ask("get_run", run=self.wait()["run"])
        need(run["cleaned"] == plan["files"], f"not everything was cleaned: {run}")
        return row, run

    def put_back(self, run):
        back = self.ask("restore_items", run=run["id"])
        need(back["returned"] == run["cleaned"] and not back["stayed"], f"not everything came back: {back}")


# --- Files -----------------------------------------------------------------------------------------------------------


def picture(folders):
    """Every file below these folders with its contents."""
    seen = {}
    for folder in folders:
        for path in sorted(folder.rglob("*")):
            try:
                if path.is_file() and not path.is_symlink():
                    seen[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
            except OSError:
                seen[str(path)] = "closed"
    return seen


def still(files, seconds=10):
    """Waits until none of these files changes anymore. Apps and the system go on writing after the last window is closed, and
    under other names. PhClean rightly leaves such files alone, and the test must not blame it for the change."""
    last, quiet = None, 0
    for _ in range(180):
        now = {}
        for path in files():
            try:
                now[path] = (path.stat().st_size, path.stat().st_mtime_ns)
            except OSError:
                pass
        quiet = quiet + 1 if now == last else 0
        if quiet >= seconds:
            return set(now)
        last = now
        time.sleep(1)
    raise Failed("the files did not come to rest within three minutes")


def below(folders):
    return lambda: [p for f in folders for p in f.rglob("*") if p.is_file() and not p.is_symlink()]


def compare(before, after, caches, what):
    """Only files in cache folders may be missing. Nothing may be new or different."""
    inside = lambda p: any(pathlib.Path(p).is_relative_to(c) for c in caches)
    lost = [p for p in before if p not in after and not inside(p)]
    changed = [p for p in after if before.get(p) != after[p] and not inside(p)]
    need(not lost, f"{what}: lost {lost[:5]}")
    need(not changed, f"{what}: changed {changed[:5]}")
    return len([p for p in before if not inside(p)])


def fresh(folder):
    """For the log: what was read or written in the last hour, and when."""
    now, found = time.time(), []
    for path in below([folder])():
        read, written = (round(now - t) for t in (path.stat().st_atime, path.stat().st_mtime))
        if min(read, written) < 3600:
            found.append(f"{path.relative_to(folder)} read {read} s ago, written {written} s ago")
    return "; ".join(found[:8])


def older(folder, days):
    then = time.time() - days * 86400
    for path in folder.rglob("*"):
        if path.is_file() and not path.is_symlink():
            os.utime(path, (then, then))


# --- Programs --------------------------------------------------------------------------------------------------------


def running(names):
    if WINDOWS:
        out = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout.lower()
        return any(f'"{n.lower()}"' in out for n in names)
    return any(subprocess.run(["pgrep", "-x", n[:15] if LINUX else n], capture_output=True).returncode == 0 for n in names)


def close(names, quit_name=None, started=None):
    """Asks the app to close, as a user would. Force only for what stays in the background after that."""
    for step in range(60):
        if started:
            started.poll()  # otherwise a program that has ended stays in the list
        if not running(names):
            time.sleep(1)
            return
        force = step >= 30
        if WINDOWS:
            for n in names:
                subprocess.run(["taskkill", "/IM", n] + (["/F", "/T"] if force else []), capture_output=True)
        elif MAC and quit_name and step == 0:
            subprocess.run(["osascript", "-e", f'quit app "{quit_name}"'], capture_output=True, timeout=20)
        elif step == 0 and started:
            # Only the main program. If its helpers ended at the same moment, they could not save their data.
            if "flatpak" in str(started.args[0]):
                # A signal to flatpak ends everything inside at once. The oldest program of that name is the main one.
                any(subprocess.run(["pkill", "-TERM", "-o", "-x", n], capture_output=True).returncode == 0 for n in names)
            else:
                started.terminate()
        elif step >= 20:
            for n in names:
                subprocess.run(["pkill", "-KILL" if force else "-TERM", "-x", n[:15] if LINUX else n], capture_output=True)
        time.sleep(1)
    raise Failed(f"{names} did not close")


# --- The page that a browser visits ----------------------------------------------------------------------------------

PAGE = """<!doctype html><meta charset="utf-8"><title>PhClean test</title><body><script>
const write = location.search === '?write'
const open = () => new Promise((done, fail) => {
  const ask = indexedDB.open('notes', 1)
  ask.onupgradeneeded = () => ask.result.createObjectStore('all')
  ask.onsuccess = () => done(ask.result)
  ask.onerror = () => fail(ask.error)
})
const run = (db, mode, work) => new Promise((done, fail) => {
  const t = db.transaction('all', mode, { durability: 'strict' }), ask = work(t.objectStore('all'))
  t.oncomplete = () => done(ask.result)
  t.onerror = () => fail(t.error)
})
async function go() {
  if (write) {
    document.cookie = 'login=me; max-age=8640000; path=/'
    localStorage.setItem('draft', 'my text')
    await run(await open(), 'readwrite', (s) => s.put('my note', 1))
  }
  await Promise.all(Array.from({ length: COUNT }, (_, n) => new Promise((done) => {
    const i = new Image()
    i.onload = i.onerror = done
    i.src = `/picture-${n}.svg`
    document.body.append(i)
  })))
  const state = { cookie: document.cookie, local: localStorage.getItem('draft'), note: await run(await open(), 'readonly', (s) => s.get(1)) }
  await fetch('/report', { method: 'POST', body: JSON.stringify(state) })
}
go().catch((e) => fetch('/report', { method: 'POST', body: JSON.stringify({ error: String(e) }) }))
</script>""".replace("COUNT", str(PICTURES))


class Site(http.server.BaseHTTPRequestHandler):
    asked, report, count = set(), None, 0

    def answer(self, kind, body, keep=False):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "public, max-age=31536000, immutable" if keep else "no-store")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path.startswith("/picture-"):
            Site.asked.add(self.path)
            noise = hashlib.sha256(self.path.encode()).hexdigest() * 6000
            self.answer("image/svg+xml", f'<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><!--{noise}--></svg>'.encode(), keep=True)
        else:
            self.answer("text/html", PAGE.encode())

    def do_POST(self):
        report = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        # Firefox soon loads the page once more without any login, to draw a small picture for its start page.
        if Site.report is None:
            Site.count, Site.report = len(Site.asked), report
        self.answer("text/plain", b"ok")

    def log_message(self, *_):
        pass


class Server(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True


SERVER = Server(("127.0.0.1", 0), Site)
ADDRESS = f"http://127.0.0.1:{SERVER.server_port}/"
threading.Thread(target=SERVER.serve_forever, daemon=True).start()


def cookie_is_saved(folders):
    files = [f for d in folders for name in ("Cookies*", "cookies.sqlite*") for f in d.rglob(name) if f.is_file()]
    return any(b"127.0.0.1" in f.read_bytes() for f in files)


def profiles(folders):
    """For the log: which profiles exist, and when their data last changed."""
    names = ("Cookies*", "cookies.sqlite*", "webappsstore*", "ls", "idb", "profiles.ini", "installs.ini")
    files = sorted({f for d in folders for n in names for f in d.rglob(n)})
    return "\n".join(f"{time.ctime(f.stat().st_mtime)}  {f.stat().st_size:>9}  {f}" for f in files)


def visit(browser, query):
    """Opens the page, waits for its report and closes the browser. Returns the report and the pictures it asked for."""
    Site.asked, Site.report, Site.count = set(), None, 0
    log = open(pathlib.Path(tempfile.gettempdir()) / "phclean-browser.log", "ab")
    try:
        started = subprocess.Popen([str(a) for a in browser["start"]] + [ADDRESS + query], stdout=log, stderr=log)
    except OSError as e:
        raise Missing(str(e)) from e
    end = time.time() + 90
    while Site.report is None and time.time() < end:
        time.sleep(0.2)
    # Browsers write the cookie to the disk some time later, or when they close.
    time.sleep(4)
    if LINUX and query:
        # A signal is all that a test can send there, and the browsers save little after it.
        end = time.time() + 60
        while not cookie_is_saved(browser["data"]) and time.time() < end:
            time.sleep(1)
        time.sleep(10)
    close(browser["programs"], browser.get("quit"), started)
    if Site.report is None:
        log.close()
        print(pathlib.Path(log.name).read_text(errors="replace")[-1500:], flush=True)
        raise Missing("the browser did not open the page")
    return Site.report, Site.count


def test_browser(phclean, browser):
    rule = f"{SYSTEM}.{browser['rule']}"
    state = {"cookie": "login=me", "local": "my text", "note": "my note"}
    need(visit(browser, "?write") == (state, PICTURES), f"first visit: {Site.report}, {Site.count} pictures")
    again, asked = visit(browser, "")
    if again != state:
        print(profiles(browser["data"]), flush=True)
    need(again == state, f"second visit: {again}")
    need(asked == 0, f"the pictures were not in the cache before the cleaning, {asked} asked")

    still(below(browser["data"]))
    before = picture(browser["data"])
    need(before, f"no data in {browser['data']}")
    row, run = phclean.clean(rule)
    after = picture(browser["data"])
    kept = compare(before, after, browser["caches"], "cleaning")
    need(len(after) < len(before), "no file left")
    phclean.put_back(run)
    need(picture(browser["data"]) == before, "putting back did not give the same files")

    ways = ["trash"] + (["delete"] if row["class"] == "safe" else [])
    for way in ways:
        still(below(browser["data"]))
        before = picture(browser["data"])
        _, run = phclean.clean(rule, way)
        compare(before, picture(browser["data"]), browser["caches"], way)
        need((run["can_return"] > 0) == (way == "trash"), f"{way}: {run}")
        saved = profiles(browser["data"])
        state_now, asked = visit(browser, "")
        if state_now != state:
            print(saved, "\n--- after the visit ---\n" + profiles(browser["data"]), flush=True)
        need(state_now == state, f"after {way}: the browser lost something: {state_now}")
        need(asked == PICTURES, f"after {way}: only {asked} pictures were loaded again")
        need(visit(browser, "") == (state, 0), f"after {way}: the cache does not work any more")
    return f"{run['cleaned']} files, {row['bytes'] // 1000:,} KB. {kept} other files unchanged. Ways: {', '.join(ways)}"


def first(*paths):
    for p in paths:
        found = shutil.which(p) if "/" not in str(p) and "\\" not in str(p) else (str(p) if pathlib.Path(p).exists() else None)
        if found:
            return found
    raise Missing("not installed")


def browsers():
    """How to start each browser, where its data is, and which folders are its cache."""
    chromium = ["--no-first-run", "--no-default-browser-check", "--disable-search-engine-choice-screen", "--password-store=basic", "--use-mock-keychain"]
    fire = ["--new-instance"] if LINUX else []
    if WINDOWS:
        local, roaming = pathlib.Path(os.environ["LOCALAPPDATA"]), pathlib.Path(os.environ["APPDATA"])
        programs = [pathlib.Path(os.environ[v]) for v in ("ProgramFiles", "ProgramFiles(x86)") if v in os.environ]
        find = lambda *t: lambda: first(*[p / t_ for p in programs for t_ in t])
        chrome_data, edge_data = local / "Google/Chrome/User Data", local / "Microsoft/Edge/User Data"
        inner = lambda d: [d / "Default" / n for n in ("Cache", "Code Cache", "GPUCache")]
        fire_cache = local / "Mozilla/Firefox/Profiles"
        return {
            "chrome": lambda: dict(rule="chrome.cache", start=[find("Google/Chrome/Application/chrome.exe")(), *chromium], programs=["chrome.exe"], data=[chrome_data], caches=inner(chrome_data)),
            "edge": lambda: dict(rule="edge.cache", start=[find("Microsoft/Edge/Application/msedge.exe")(), *chromium], programs=["msedge.exe"], data=[edge_data], caches=inner(edge_data)),
            "firefox": lambda: dict(rule="firefox.cache", start=[find("Mozilla Firefox/firefox.exe")()], programs=["firefox.exe"], data=[roaming / "Mozilla", fire_cache], caches=firefox_caches(fire_cache)),
        }
    if MAC:
        caches, support = HOME / "Library/Caches", HOME / "Library/Application Support"
        app = lambda name, program: first(f"/Applications/{name}.app/Contents/MacOS/{program}")
        inner = lambda d: [d / "Default" / n for n in ("Cache", "Code Cache")]
        safari = HOME / "Library/Containers/com.apple.Safari"
        return {
            "chrome": lambda: dict(rule="chrome.cache", start=[app("Google Chrome", "Google Chrome"), *chromium], programs=["Google Chrome"], quit="Google Chrome", data=[support / "Google/Chrome", caches / "Google/Chrome"], caches=inner(caches / "Google/Chrome")),
            "edge": lambda: dict(rule="edge.cache", start=[app("Microsoft Edge", "Microsoft Edge"), *chromium], programs=["Microsoft Edge"], quit="Microsoft Edge", data=[support / "Microsoft Edge", caches / "Microsoft Edge"], caches=inner(caches / "Microsoft Edge")),
            "firefox": lambda: dict(rule="firefox.cache", start=[app("Firefox", "firefox")], programs=["firefox"], quit="Firefox", data=[support / "Firefox", caches / "Firefox"], caches=firefox_caches(caches / "Firefox/Profiles")),
            "safari": lambda: dict(rule="safari.cache", start=["/usr/bin/open", "-a", "Safari"], programs=["Safari"], quit="Safari", data=[safari], caches=[safari / "Data/Library/Caches/com.apple.Safari"]),
        }
    cache, config = HOME / ".cache", HOME / ".config"
    inner = lambda d: [d / "Default" / n for n in ("Cache", "Code Cache")]
    fire_data = [HOME / ".mozilla", config / "mozilla"]
    snap, flat = HOME / "snap/firefox/common", HOME / ".var/app/org.mozilla.firefox"
    return {
        "chrome": lambda: dict(rule="chrome.cache", start=[first("google-chrome-stable", "google-chrome"), *chromium], programs=["chrome"], data=[config / "google-chrome", cache / "google-chrome"], caches=inner(cache / "google-chrome")),
        "edge": lambda: dict(rule="edge.cache", start=[first("microsoft-edge-stable", "microsoft-edge"), *chromium], programs=["msedge"], data=[config / "microsoft-edge", cache / "microsoft-edge"], caches=inner(cache / "microsoft-edge")),
        "firefox": lambda: dict(rule="firefox.cache", start=[first("/opt/firefox/firefox", "/usr/lib/firefox/firefox"), *fire], programs=["firefox", "firefox-bin"], data=[*fire_data, cache / "mozilla"], caches=firefox_caches(cache / "mozilla/firefox")),
        "firefox-snap": lambda: dict(rule="firefox.cache", start=[first("/snap/bin/firefox"), *fire], programs=["firefox", "firefox-bin"], data=[snap], caches=firefox_caches(snap / ".cache/mozilla/firefox")),
        "chrome-flatpak": lambda: dict(rule="chrome.cache", start=[first("flatpak"), "run", "com.google.Chrome", *chromium], programs=["chrome"], data=[HOME / ".var/app/com.google.Chrome"], caches=inner(HOME / ".var/app/com.google.Chrome/cache/google-chrome")),
        "firefox-flatpak": lambda: dict(rule="firefox.cache", start=[first("flatpak"), "run", "org.mozilla.firefox"], programs=["firefox", "firefox-bin"], data=[flat], caches=firefox_caches(flat / "cache/mozilla/firefox")),
    }


class firefox_caches(list):
    """The names of the profiles are random and appear with the first start."""

    def __init__(self, profiles):
        self.profiles = profiles

    def __iter__(self):
        return iter([p / n for p in (self.profiles.iterdir() if self.profiles.exists() else []) for n in ("cache2", "startupCache")])


# --- Tools for developers --------------------------------------------------------------------------------------------


def command(*args, cwd=None, good=True, env=None):
    program = shutil.which(args[0])
    if not program:
        raise Missing("not installed")
    done = subprocess.run([program, *args[1:]], cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=400, env={**os.environ, **(env or {})})
    if good:
        need(done.returncode == 0, f"{' '.join(args)}: {done.stderr[-400:]}")
    return done


def tool(phclean, rule, work, data, caches, use, check=None, days=0):
    """`use` works once with an empty cache, once from the cache, and must work again after the cleaning."""
    use(work)
    before = picture(data)
    # After the picture, because reading a file counts as using it.
    for folder in caches:
        if days and folder.exists():
            older(folder, days)
    row, run = phclean.clean(f"{SYSTEM}.{rule}")
    kept = compare(before, picture(data), caches, "cleaning")
    if check:
        check(work)
    use(work)
    return f"{run['cleaned']} files, {row['bytes'] // 1000:,} KB. {kept} other files unchanged"


def npm(phclean, work):
    if WINDOWS:
        # GitHub's computers put it somewhere else for everybody. This is npm's own choice.
        os.environ["npm_config_cache"] = os.environ["LOCALAPPDATA"] + r"\npm-cache"
    cache = pathlib.Path(command("npm", "config", "get", "cache").stdout.strip())

    def use(folder):
        shutil.rmtree(folder / "node_modules", ignore_errors=True)
        (folder / "package.json").write_text('{"name":"x","version":"1.0.0","dependencies":{"react":"19.0.0","is-odd":"3.0.1"}}')
        command("npm", "install", "--no-audit", "--no-fund", cwd=folder)
        need((folder / "node_modules/react/package.json").exists(), "npm installed nothing")

    return tool(phclean, "npm.cache", work, [cache, HOME / ".npmrc"], [cache / "_cacache"], use, lambda _: command("npm", "cache", "verify"))


def pip(phclean, work):
    python = sys.executable
    cache = pathlib.Path(subprocess.run([python, "-m", "pip", "cache", "dir"], capture_output=True, text=True).stdout.strip() or "/missing")

    def use(folder):
        shutil.rmtree(folder / "packages", ignore_errors=True)
        command(python, "-m", "pip", "install", "--quiet", "--disable-pip-version-check", "--target", str(folder / "packages"), "requests==2.32.3")
        need((folder / "packages/requests").exists(), "pip installed nothing")

    return tool(phclean, "pip.cache", work, [cache], [cache / "http", cache / "http-v2"], use, days=1)


def cargo(phclean, work):
    home = pathlib.Path(os.environ.get("CARGO_HOME", HOME / ".cargo"))

    def use(folder):
        (folder / "src").mkdir(exist_ok=True)
        (folder / "src/main.rs").write_text("fn main() { println!(\"{}\", itoa::Buffer::new().format(7)) }")
        (folder / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\nitoa = "1"\n[workspace]\n')
        shutil.rmtree(home / "registry/src", ignore_errors=True)
        need(command("cargo", "run", "--quiet", cwd=folder).stdout.strip() == "7", "cargo built nothing")

    return tool(phclean, "cargo.cache", work, [home / "registry/cache", home / "bin"], [home / "registry/cache"], use)


def gradle(phclean, work):
    home = HOME / ".gradle"

    def use(folder):
        (folder / "settings.gradle").write_text("rootProject.name = 'x'\n")
        (folder / "build.gradle").write_text(
            "repositories { mavenCentral() }\nconfigurations { some }\ndependencies { some 'com.google.code.gson:gson:2.11.0' }\n"
            "tasks.register('show') { def f = configurations.some; doLast { f.files.each { println it.name } } }\n"
        )
        out = command("gradle", "--no-daemon", "-q", "show", cwd=folder).stdout
        need("gson-2.11.0.jar" in out, f"gradle found nothing: {out}")

    caches = home / "caches/modules-2/files-2.1"
    return tool(phclean, "gradle.cache", work, [caches], [caches], use, days=40)


def code_folder():
    return pathlib.Path(os.environ["APPDATA"]) / "Code" if WINDOWS else HOME / "Library/Application Support/Code" if MAC else HOME / ".config/Code"


def vscode(phclean, _work):
    data = code_folder()
    if WINDOWS:
        program = first(pathlib.Path(os.environ["LOCALAPPDATA"]) / "Programs/Microsoft VS Code/Code.exe", pathlib.Path(os.environ["ProgramFiles"]) / "Microsoft VS Code/Code.exe")
    else:
        program = first("/Applications/Visual Studio Code.app/Contents/MacOS/Code", "/Applications/Visual Studio Code.app/Contents/MacOS/Electron") if MAC else first("/usr/share/code/code", "/snap/code/current/usr/share/code/code")
    names = [pathlib.Path(program).name]

    def start():
        begun = time.time()
        started = subprocess.Popen([program, "--disable-workspace-trust", "--password-store=basic"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        end = time.time() + 60
        window = lambda: any(p.stat().st_mtime >= begun - 1 for p in (data / "logs").glob("*/window*/renderer.log"))
        while time.time() < end and not window():
            time.sleep(0.5)
        shown = window()
        time.sleep(6)
        close(names, "Visual Studio Code", started)
        return shown

    if not start():
        raise Missing("the window did not open here")
    (data / "User").mkdir(exist_ok=True)
    (data / "User/settings.json").write_text('{ "editor.fontSize": 17 }')
    start()
    results = []
    still(below([data]))
    for rule, caches in (("vscode.cache", [data / "CachedData"]), ("vscode.logs", [data / "logs"])):
        before = picture([data])
        older(data / "logs", 3)
        row, run = phclean.clean(f"{SYSTEM}.{rule}", folder=caches[0])
        kept = compare(before, picture([data]), caches, rule)
        results.append(f"{rule}: {run['cleaned']} files, {row['bytes'] // 1000:,} KB, {kept} other files unchanged")
    need(start(), "the window does not open after the cleaning")
    need("17" in (data / "User/settings.json").read_text(), "the settings changed")
    return ". ".join(results)


def crash(phclean, _work):
    if LINUX:
        raise Missing("no rule: only an administrator can read these reports")
    folder = HOME / "Library/Logs/DiagnosticReports" if MAC else pathlib.Path(os.environ["LOCALAPPDATA"]) / "CrashDumps"
    reports = lambda: {p for p in folder.glob("*") if p.is_file()} if folder.exists() else set()

    def end_badly():
        before = reports()
        how = "import ctypes; ctypes.windll.kernel32.RaiseFailFastException(None, None, 0)" if WINDOWS else "import os; os.abort()"
        subprocess.run([sys.executable, "-c", how], capture_output=True)
        for _ in range(90):
            new = reports() - before
            if new:
                return still(lambda: reports() - before)
            time.sleep(1)
        raise Missing("the system wrote no report")

    old = end_badly()
    # Before they get old, because reading a file counts as using it.
    content = {p: p.read_bytes() for p in old}
    older(folder, 3)
    new = end_badly()
    content |= {p: p.read_bytes() for p in new}
    row, run = phclean.clean("win.crash-dumps" if WINDOWS else "mac.crash-reports")
    need(not old & reports() and new <= reports(), "the wrong reports went away")
    phclean.put_back(run)
    # macOS moves old reports into "Retired" by itself, at any time. The file must be there with the same content.
    moved = {p for p in (old | new) - reports() if MAC and (folder / "Retired" / p.name).is_file() and (folder / "Retired" / p.name).read_bytes() == content[p]}
    gone = (old | new) - reports() - moved
    need(not gone, f"not back: {sorted(p.name for p in gone)}. The folder now: {sorted(str(p.relative_to(folder)) for p in folder.rglob('*'))}")
    return f"{run['cleaned']} files, {row['bytes'] // 1000:,} KB, then put back. A new report stayed"


def thumbnails(phclean, _work):
    if MAC:
        raise Missing("no rule on this system")
    if WINDOWS:
        raise Missing("needs a person at the desktop")
    if not shutil.which("busctl") or not pathlib.Path("/usr/share/dbus-1/services/org.xfce.Tumbler.Thumbnailer1.service").exists():
        raise Missing("not installed")
    pictures = HOME / f"phclean-pictures-{os.getpid()}"
    pictures.mkdir()
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    for n in range(5):
        lines = b"".join(b"\0" + os.urandom(3 * 400) for _ in range(300))
        head = struct.pack(">IIBBBBB", 400, 300, 8, 2, 0, 0, 0)
        (pictures / f"{n}.png").write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(lines)) + part(b"IEND", b""))
    cache = HOME / ".cache/thumbnails"
    small = lambda: len(list(cache.rglob("*.png")))

    def show():
        """What a file manager does when it opens a folder."""
        files = [p.as_uri() for p in sorted(pictures.iterdir())]
        name, place = "org.freedesktop.thumbnails.Thumbnailer1", "/org/freedesktop/thumbnails/Thumbnailer1"
        command("busctl", "--user", "call", name, place, name, "Queue", "asasssu", str(len(files)), *files, str(len(files)), *["image/png"] * len(files), "normal", "foreground", "0")
        for _ in range(60):
            if small() >= len(files):
                return
            time.sleep(0.5)
        raise Failed(f"only {small()} thumbnails")

    try:
        show()
        before = picture([pictures])
        row, run = phclean.clean("linux.thumbnails")
        need(small() == 0, "thumbnails stayed")
        phclean.put_back(run)
        need(small() == run["cleaned"], "not back")
        phclean.clean("linux.thumbnails")
        show()
        compare(before, picture([pictures]), [], "cleaning")
    finally:
        shutil.rmtree(pictures)
    return f"{run['cleaned']} files, {row['bytes'] // 1000:,} KB. Put back, cleaned again, and made again by the system"


def temp(phclean, _work):
    folder = pathlib.Path(tempfile.gettempdir()) / f"some-app-{os.getpid()}"
    folder.mkdir()
    for name in ("old.tmp", "new.tmp"):
        (folder / name).write_bytes(b"x" * 5000)
    then = time.time() - 60 * 86400
    os.utime(folder / "old.tmp", (then, then))
    row, run = phclean.clean(f"{SYSTEM}.temp")
    need(not (folder / "old.tmp").exists() and (folder / "new.tmp").exists(), "wrong temporary files")
    phclean.put_back(run)
    need((folder / "old.tmp").exists(), "not back")
    return f"{run['cleaned']} files, {row['bytes'] // 1000:,} KB, then put back. A new file stayed"


def main():
    program, *wanted = sys.argv[1:]
    phclean = PhClean(program)
    overview = phclean.ask("get_overview")
    need(overview["mode"] == "real", f"not the full version: {overview}")
    if overview["administrator"]:
        sys.exit("PhClean has administrator rights here, so it only looks. Start this test without them.")
    all_tests = {name: (lambda make: lambda p, _: test_browser(p, make()))(make) for name, make in browsers().items()}
    all_tests.update(npm=npm, pip=pip, cargo=cargo, gradle=gradle, vscode=vscode, temp=temp, crash=crash, thumbnails=thumbnails)
    lines, bad = ["| App | Result | Details |", "|---|---|---|"], False
    for name, test in all_tests.items():
        if wanted and name not in wanted:
            continue
        begun = time.time()
        work = pathlib.Path(tempfile.mkdtemp(prefix="phclean-app-"))
        try:
            result, details = "PASS", test(phclean, work)
        except Missing as e:
            result, details = "not run", str(e)
        except Failed as e:
            result, details, bad = "**FAIL**", str(e), True
        except Exception as e:  # noqa: BLE001 - one app must not hide the others
            result, details, bad = "**FAIL**", f"{type(e).__name__}: {e}", True
        shutil.rmtree(work, ignore_errors=True)
        lines.append(f"| {name} | {result} | {details} |")
        print(lines[-1], f"({time.time() - begun:.0f} s)", flush=True)
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    sys.exit(bad)


main()
