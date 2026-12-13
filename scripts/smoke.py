"""Smoke-test the cli-dashboard binary in a real pseudo-terminal.

Usage: cargo build --release && python3 scripts/smoke.py [path/to/binary]

Runs the binary with throwaway XDG config/data folders and HOME in a fresh temp directory,
so your real ~/.config and ~/.local/share are never touched. Exits 1 if any check fails.
Unix only (Linux, macOS).
"""
import re, os, pty, sys, time, signal, struct, fcntl, termios, select, shutil, tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.join(ROOT, "target/release/cli-dashboard")
if not os.access(BIN, os.X_OK):
    sys.exit(f"binary not found: {BIN} (run `cargo build --release` first)")
BASE = tempfile.mkdtemp(prefix="cli-dashboard-smoke-")
env = dict(os.environ, XDG_CONFIG_HOME=f"{BASE}/config", XDG_DATA_HOME=f"{BASE}/data",
           HOME=f"{BASE}/home", TERM="xterm-256color", EDITOR="true", VISUAL="")
os.makedirs(env["HOME"])


def spawn():
    pid, fd = pty.fork()
    if pid == 0:
        os.execve(BIN, [BIN], env)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
    os.kill(pid, signal.SIGWINCH)
    return pid, fd


def read(fd, secs):
    out, end = b"", time.time() + secs
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try:
                out += os.read(fd, 65536)
            except OSError:
                break
    return out


def send(fd, s, pause=0.3):
    os.write(fd, s.encode())
    return read(fd, pause)


LAST = {}
def wait(pid, secs=3, fd=None):
    end = time.time() + secs
    LAST["out"] = b""
    while time.time() < end:
        if fd is not None:
            LAST["out"] += read(fd, 0.05)  # keep draining so the app never blocks on output
        p, status = os.waitpid(pid, os.WNOHANG)
        if p:
            return status
        time.sleep(0.02)
    os.kill(pid, signal.SIGKILL)
    return None


results = []
def check(name, ok, detail=""):
    results.append(ok)
    print(("PASS " if ok else "FAIL ") + name + (f"  ({detail})" if detail and not ok else ""))

# --- Run 1: startup, add a todo, open help, quit with q
t0 = time.time()
pid, fd = spawn()
out = read(fd, 1.5)
text = out.decode("utf-8", "replace")
check("enters alternate screen", "\x1b[?1049h" in text)
for title in ("Todos", "Calendar", "Notes"):
    check(f"shows {title} widget", title in text)
check("default config written", os.path.exists(f"{BASE}/config/cli-dashboard/config.toml"))
check("notes folder created", os.path.isdir(f"{BASE}/data/cli-dashboard/notes"))

send(fd, "a")
send(fd, "Smoke test due:today")
send(fd, "\r", 0.6)
todos = f"{BASE}/data/cli-dashboard/todos.md"
content = open(todos).read() if os.path.exists(todos) else ""
today = time.strftime("%Y-%m-%d")
check("todo saved with expanded date", content == f"- [ ] Smoke test due:{today}\n", repr(content))
send(fd, " ", 0.5)
content = open(todos).read() if os.path.exists(todos) else ""
check("space marks it done", content.startswith("- [x] Smoke test"), repr(content))

help_out = send(fd, "?", 0.5).decode("utf-8", "replace")
check("help overlay opens", "Reload" in help_out or "reload" in help_out, help_out[-200:])
send(fd, "x")  # any key closes help

tail = send(fd, "q", 0.5)
status = wait(pid, fd=fd)
tail += read(fd, 0.2)
check("q quits with exit 0", status is not None and os.WIFEXITED(status) and os.WEXITSTATUS(status) == 0, str(status))
check("leaves alternate screen on quit", b"\x1b[?1049l" in tail)
check("shows cursor on quit", b"\x1b[?25h" in tail)
os.close(fd)

# --- Run 2: outside edit is picked up; SIGTERM restores terminal
pid, fd = spawn()
read(fd, 1.0)
with open(todos, "a") as f:
    f.write("- [ ] Added outside\n")
seen = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", read(fd, 2.5).decode("utf-8", "replace"))
check("outside edit shown within 2.5 s", "Added" in seen and "outside" in seen)
os.kill(pid, signal.SIGTERM)
status = wait(pid, fd=fd)
tail = LAST["out"] + read(fd, 0.3)
check("SIGTERM exits cleanly", status is not None and os.WIFEXITED(status), str(status))
check("SIGTERM leaves alternate screen", b"\x1b[?1049l" in tail)
os.close(fd)

# --- Run 3: Notes: create a note via n (EDITOR=true exits immediately)
pid, fd = spawn()
read(fd, 1.0)
send(fd, "\x1bl")  # Alt-l: move right (to notes, nearest by centre)
send(fd, "n")
send(fd, "Smoke note")
send(fd, "\r", 1.0)
check("note file created", os.path.exists(f"{BASE}/data/cli-dashboard/notes/Smoke note.md"))
screen = read(fd, 0.5).decode("utf-8", "replace")
send(fd, "q", 0.3)
status = wait(pid, fd=fd)
check("quits after editor hand-off", status is not None and os.WIFEXITED(status))
os.close(fd)

# --- Run 4: broken config shows banner, app still runs
with open(f"{BASE}/config/cli-dashboard/config.toml", "w") as f:
    f.write('[layout]\nwidget = "weather"\n')
pid, fd = spawn()
text = read(fd, 1.5).decode("utf-8", "replace")
check("bad config shows banner", "Config error" in text, text[-300:])
check("default layout visible below banner", all(t in text for t in ("Todos", "Calendar", "Notes")))
send(fd, "q", 0.3)
check("quits", wait(pid, fd=fd) is not None)
os.close(fd)

# --- Run 5: timed todos come due, periods, due-time shortcuts (v0.2)
os.remove(f"{BASE}/config/cli-dashboard/config.toml")
past = time.strftime("%Y-%m-%dT%H:%M", time.localtime(time.time() - 120))
with open(todos, "w") as f:
    f.write(f"# Smoke\n- [ ] Ring now due:{past}\n- [ ] Plain todo\n")
pid, fd = spawn()
text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", read(fd, 1.5).decode("utf-8", "replace"))
check("due timed todo counted in title", "1 due!" in text, text[-300:])
check("groups shown", "Today" in text and "Unscheduled" in text, text[-300:])
text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", send(fd, "p", 0.5).decode("utf-8", "replace"))
check("p switches to 30 days", "30 days" in text, text[-300:])
send(fd, "a", 0.2)
send(fd, "Smoke reminder due:+15m\r", 0.5)
content = open(todos).read()
check("due:+15m saved as full due time", re.search(r"Smoke reminder due:\d{4}-\d\d-\d\dT\d\d:\d\d\n", content) is not None,
      repr(content))
send(fd, "q", 0.3)
check("quits after v0.2 checks", wait(pid, fd=fd) is not None)
os.close(fd)

print(f"\n{sum(results)}/{len(results)} checks passed")
shutil.rmtree(BASE, ignore_errors=True)
sys.exit(0 if all(results) else 1)
