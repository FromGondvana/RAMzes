"""Run the normal and cancelled probe in a throwaway Linux QEMU VM."""
import argparse
import os
from pathlib import Path
import select
import shutil
import subprocess
import tempfile
import time


def check(efi, ovmf, cancel):
    with tempfile.TemporaryDirectory() as tmp:
        disk = Path(tmp) / "esp"
        boot = disk / "EFI" / "BOOT"
        boot.mkdir(parents=True)
        shutil.copyfile(efi, boot / "BOOTX64.EFI")
        variables = Path(tmp) / "vars.fd"
        shutil.copyfile(ovmf / "OVMF_VARS_4M.fd", variables)
        cmd = [
            "qemu-system-x86_64", "-machine", "q35,accel=tcg", "-m", "256",
            "-net", "none", "-display", "none", "-serial", "stdio",
            "-monitor", "none", "-no-reboot",
            "-drive", f"if=pflash,unit=0,format=raw,readonly=on,file={ovmf}/OVMF_CODE_4M.fd",
            "-drive", f"if=pflash,unit=1,format=raw,file={variables}",
            "-drive", f"id=stick,if=none,format=raw,readonly=on,file=fat:ro:{disk}",
            "-device", "qemu-xhci", "-device", "usb-storage,drive=stick,removable=on",
        ]
        output = bytearray()
        sent = False
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT) as vm:
            try:
                deadline = time.monotonic() + 90
                while time.monotonic() < deadline:
                    if not select.select([vm.stdout], [], [], 1)[0]:
                        continue
                    chunk = os.read(vm.stdout.fileno(), 4096)
                    if not chunk:
                        break
                    output.extend(chunk)
                    if cancel and not sent and b"09 / 10   Bit Fade" in output:
                        vm.stdin.write(b"\x1b")
                        vm.stdin.flush()
                        sent = True
                    if b"Returning to firmware" in output:
                        break
            finally:
                if vm.poll() is None:
                    vm.terminate()
                    try:
                        vm.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        vm.kill()
        print(output.decode(errors="replace"))
        if cancel:
            success = sent and b"CANCELLED:" in output and b"PASS:" not in output
        else:
            success = (b"Completed 10 algorithms, 161 verifications." in output
                       and b"PASS: no mismatches in the 4 MiB test buffer." in output)
        if not success or b"Returning to firmware" not in output:
            raise SystemExit("UEFI probe did not reach the expected outcome")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("efi", type=Path)
    parser.add_argument("--ovmf", type=Path, default=Path("/usr/share/OVMF"))
    args = parser.parse_args()
    for cancel in (False, True):
        check(args.efi, args.ovmf.resolve(), cancel)
