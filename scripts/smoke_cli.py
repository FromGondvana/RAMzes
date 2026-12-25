"""Small integration runs against a built CLI. Uses disposable report storage."""
import argparse
import csv
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile


def verify(exe, root):
    env = dict(os.environ, XDG_CONFIG_HOME=str(root), APPDATA=str(root))
    version = subprocess.check_output([exe, "-version"], env=env, text=True).strip()
    print(version, flush=True)

    def run(*args, expected=0):
        proc = subprocess.run([exe, *args], env=env, capture_output=True, timeout=60)
        if proc.returncode != expected:
            raise RuntimeError((args, proc.returncode, proc.stdout[:1024], proc.stderr[:1024]))
        report = json.loads(proc.stdout)
        if report["Application"] != version or report["Errors"] or report["Faults"]:
            raise RuntimeError(report)
        print(*args, report["Status"], report["Done"], "/", report["Steps"], flush=True)
        return report

    def completed(result, steps):
        if (result["Done"], result["Steps"], result["Status"]) != (steps, steps, "completed"):
            raise RuntimeError(result)

    export = root / "report.csv"
    completed(run("-mode", "quick", "-mib", "4", "-threads", "1", "-csv", export), 2)
    with export.open(encoding="utf-8-sig", newline="") as file:
        row = next(csv.DictReader(file))
        if row["status"] != "completed" or row["application"] != version:
            raise RuntimeError(row)
    completed(run("-mode", "standard", "-mib", "8"), 6)
    completed(run("-mode", "deep", "-mib", "4", "-fade", "1"), 30)
    completed(run("-mode", "custom", "-algorithms", "Modulo Pattern,March C-",
                  "-passes", "3", "-mib", "8", "-stop-on-error"), 6)
    bench = run("-mode", "benchmark", "-mib", "16", "-rounds", "1")
    if not bench["Results"] or bench["Status"] != "completed":
        raise RuntimeError(bench)
    for args in [("-mode", "custom", "-algorithms", "March C-,March C-"),
                 ("-mib", str(2**63 - 1))]:
        invalid = run(*args, expected=2)
        if invalid["Status"] != "failed" or invalid["Done"]:
            raise RuntimeError(invalid)
    if os.name == "posix":
        with subprocess.Popen([exe, "-mode", "custom", "-mib", "2", "-algorithms",
                               "Bit Fade", "-fade", "5"], env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE) as active:
            try:
                if b"Bit Fade" not in active.stderr.readline():
                    raise RuntimeError("The first process did not start Bit Fade")
                blocked = run("-mib", "2", expected=2)
                if "another RAMzes" not in blocked["Message"]:
                    raise RuntimeError(blocked)
                active.send_signal(signal.SIGINT)
                cancelled = json.loads(active.communicate(timeout=5)[0])
                if active.returncode != 130 or cancelled["Status"] != "cancelled":
                    raise RuntimeError(cancelled)
                print("Concurrent run blocked, cancellation returned 130")
            finally:
                if active.poll() is None:
                    active.kill()
    completed(run("-mib", "2"), 2)
    history = list((root / "KOS MemTest/history").glob("*.json"))
    if len(history) != (10 if os.name == "posix" else 8):
        raise RuntimeError("Unexpected history size", len(history))
    for item in history:
        if json.loads(item.read_bytes())["Application"] != version:
            raise RuntimeError(item)
    print("Validated", len(history), "saved reports")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    with tempfile.TemporaryDirectory() as temp:
        verify(parser.parse_args().exe.resolve(), Path(temp).resolve())
