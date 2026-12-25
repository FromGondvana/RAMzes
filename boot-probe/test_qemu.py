"""Exercise the actual EFI binary in a throwaway, diskless QEMU/OVMF VM."""
import argparse
import json
from pathlib import Path
import shutil
import select
import subprocess
import tempfile
import time


def test_mismatch(ovmf, screenshots):
    # Build only in a disposable copy. The shipping binary and core contain
    # no switch that can enable injection at runtime.
    source = Path(__file__).resolve().parent
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        copy = root / "boot-probe"
        core = root / "crates/ramzes-core"
        shutil.copytree(source, copy, ignore=shutil.ignore_patterns("target",".git"))
        shutil.copytree(source.parent/"crates/ramzes-core", core)
        lib = core/"src/lib.rs"
        original = lib.read_text()
        hook = "fn before_read(&mut self, _data: &mut [u64]) {"
        if original.count(hook) != 1:
            raise RuntimeError("Update the integration fixture for the current core")
        lib.write_text(original.replace(hook, hook+"\n        _data[10] ^= 1 << 42;"))
        target = "x86_64-unknown-uefi"
        subprocess.run(["cargo", "build", "--release", "--locked", "--target", target,
                        "--target-dir", str(root/"target")], cwd=copy, check=True)
        check(root/"target"/target/"release/ramzes-boot-probe.efi", ovmf, screenshots, fixture=True)


def check(efi, ovmf, screenshots=None, *, text=False, fixture=False):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        disk = root / "esp"
        boot = disk / "EFI" / "BOOT"
        boot.mkdir(parents=True)
        shutil.copyfile(efi, boot / "BOOTX64.EFI")
        variables = root / "vars.fd"
        shutil.copyfile(ovmf / "OVMF_VARS_4M.fd", variables)
        serial = root / "serial.log"
        cmd = [
            "qemu-system-x86_64", "-machine", "q35,accel=tcg", "-m", "256",
            "-net", "none", "-display", "none", "-serial", f"file:{serial}",
            "-monitor", "none", "-no-reboot", "-qmp", "stdio",
            "-drive", f"if=pflash,unit=0,format=raw,readonly=on,file={ovmf}/OVMF_CODE_4M.fd",
            "-drive", f"if=pflash,unit=1,format=raw,file={variables}",
            "-drive", f"id=stick,if=none,format=raw,readonly=on,file=fat:ro:{disk}",
            "-device", "qemu-xhci", "-device", "usb-storage,drive=stick,removable=on",
        ]
        if text:
            cmd.extend(["-vga", "none"])
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0) as vm:
            try:
                offset = 0

                def expect(marker, timeout=60):
                    nonlocal offset
                    deadline = time.monotonic() + timeout
                    while time.monotonic() < deadline and vm.poll() is None:
                        if serial.exists():
                            buf = serial.read_bytes()[offset:]
                            end = buf.find(marker.encode())
                            if end >= 0:
                                offset += end + len(marker)
                                return buf[:end].decode(errors="replace")
                        time.sleep(.04)
                    raise RuntimeError(f"Missing serial output: {marker}")

                expect("RAMzes ")
                stream = vm.stdout
                stream.readline()

                def execute(name, **args):
                    vm.stdin.write(json.dumps({"execute": name, "arguments": args}).encode()+b"\n")
                    while True:
                        if not select.select([stream], [], [], 8)[0]:
                            raise TimeoutError(name)
                        message = json.loads(stream.readline())
                        if "return" in message:
                            return
                        if "error" in message:
                            raise RuntimeError(message)

                execute("qmp_capabilities")

                def key(code):
                    execute("send-key", keys=[{"type": "qcode", "data": code}], **{"hold-time": 45})
                    time.sleep(.16)

                def capture(name):
                    if screenshots is None:
                        return
                    screenshots.mkdir(parents=True, exist_ok=True)
                    time.sleep(.2)
                    execute("screendump", filename=str((screenshots / (name+".ppm")).resolve()))

                if text:
                    expect("Selected: 6 algorithms")
                    key("ret")
                    expect("Completed 6 steps, 26 verifications.")
                    expect("PASS: no mismatches in the 4 MiB test buffer.")
                    key("esc")
                    return

                expect("Hybrid GOP ready")
                time.sleep(.35)
                if fixture:
                    key("ret")
                    expect("MISMATCH Address Pattern pass 1 at buffer byte +80")
                    expect("XOR 0000040000000000")
                    expect("Bit 42: 0 -> 1")
                    expect("FAILED: DEVICE_ERROR")
                    capture("mismatch")
                    key("esc")
                    return
                capture("setup")
                key("l")
                capture("setup-en")
                if screenshots and (screenshots/"setup.ppm").read_bytes() == (screenshots/"setup-en.ppm").read_bytes():
                    raise RuntimeError("Language switch did not change display")
                key("l")
                key("down")
                key("ret")
                expect("Starting 30 steps")
                expect("09 / 30   Bit Fade")
                capture("running")
                key("esc")
                segment = expect("CANCELLED: test incomplete.")
                if "PASS:" in segment:
                    raise RuntimeError("Cancelled run also reported success")
                capture("cancelled")
                key("ret")
                key("1")
                key("ret")
                expect("Completed 2 steps, 3 verifications.")
                expect("PASS: no mismatches in the 4 MiB test buffer.")
                key("ret")
                key("3")
                key("ret")
                expect("Completed 30 steps, 483 verifications.", 150)
                expect("PASS: no mismatches in the 4 MiB test buffer.")
                capture("result")
                key("esc")
                expect("BdsDxe:", 8)
            finally:
                if serial.exists():
                    print(serial.read_text(errors="replace"),flush=True)
                if vm.poll() is None:
                    vm.terminate()
                    try:
                        vm.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        vm.kill()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("efi",type=Path)
    parser.add_argument("--ovmf",type=Path,default=Path("/usr/share/OVMF"))
    parser.add_argument("--screenshots",type=Path)
    parser.add_argument("--test-mismatch",action="store_true")
    args = parser.parse_args()
    check(args.efi,args.ovmf.resolve(),args.screenshots)
    check(args.efi,args.ovmf.resolve(),text=True)
    if args.test_mismatch:
        test_mismatch(args.ovmf.resolve(),args.screenshots)
