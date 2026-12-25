"""Local quality gates. Requires Python 3.11+, Rust and installed frontend dependencies."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
EFI = "x86_64-unknown-uefi"
WINDOWS = "x86_64-pc-windows-msvc" if os.name == "nt" else "x86_64-pc-windows-gnu"


def run(*args, cwd=ROOT):
    print("+", *args, flush=True)
    subprocess.run(args, cwd=cwd, check=True)


def version_check():
    manifests = [ROOT / path / "Cargo.toml" for path in (".", "crates/ramzes-core", "boot-probe")]
    packages = [tomllib.loads(p.read_text(encoding="utf-8"))["package"] for p in manifests]
    version = packages[0]["version"]
    if any(p["version"] != version for p in packages):
        raise SystemExit("Mismatched RAMzes versions in Cargo.toml files")
    for folder, expected in [(ROOT, packages[:2]), (ROOT / "boot-probe", packages[1:])]:
        lock = tomllib.loads((folder / "Cargo.lock").read_text(encoding="utf-8"))
        locked = {(pkg["name"], pkg["version"]) for pkg in lock["package"]}
        if any((pkg["name"], version) not in locked for pkg in expected):
            raise SystemExit(f"Outdated {folder / 'Cargo.lock'}")
    print("RAMzes", version, flush=True)


def frontend():
    folder = ROOT / "frontend"
    npm = shutil.which("npm.cmd" if os.name == "nt" else "npm")
    if not npm or not (folder / "node_modules/.bin").is_dir():
        raise SystemExit("Install Node.js and run npm ci in frontend first.")
    run("node", "node_modules/prettier/bin/prettier.cjs", "--check", "*.tsx", "*.css",
        "boot-preview", cwd=folder)
    run(npm, "run", "build", cwd=folder)


def rust(scope):
    packages = ["-p", "ramzes-core"] if scope == "core" else ["--workspace"]
    run("cargo", "fmt", *packages if scope == "core" else ["--all"], "--check")
    run("cargo", "test", "--locked", "--release", *packages)
    run("cargo", "clippy", "--locked", *packages, "--all-targets", "--", "-D", "warnings")
    if scope == "core":
        run("cargo", "build", "--locked", "-p", "ramzes-core", "--target", EFI, "--release")
    else:
        run("cargo", "build", "--locked", "--release", "--bin", "ramzes-cli")
        name = "ramzes-cli.exe" if os.name == "nt" else "ramzes-cli"
        run(sys.executable, "scripts/smoke_cli.py", targets() / "release" / name)


def targets(subdir="."):
    return Path(os.environ.get("CARGO_TARGET_DIR", ROOT / subdir / "target"))


def windows():
    flags = ["--locked", "--release", "--target", WINDOWS]
    run("cargo", "clippy", "--workspace", *flags, "--all-targets", "--", "-D", "warnings")
    run("cargo", "build", *flags, "--bins")


def boot(ovmf):
    manifest = ["--manifest-path", "boot-probe/Cargo.toml"]
    flags = [*manifest, "--locked", "--release", "--target", EFI]
    run("cargo", "fmt", *manifest, "--check")
    run("cargo", "clippy", *flags, "--", "-D", "warnings")
    run("cargo", "build", *flags)
    image = targets("boot-probe") / EFI / "release/ramzes-boot-probe.efi"
    run(sys.executable, "boot-probe/test_qemu.py", image, "--ovmf", ovmf, "--test-mismatch")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scope", choices=["version", "ui", "core", "app", "windows", "boot", "all"])
    parser.add_argument("--ovmf", default="/usr/share/OVMF", type=Path)
    args = parser.parse_args()
    version_check()
    if args.scope in ("ui", "windows", "all") or (args.scope == "app" and os.name == "nt"):
        frontend()
    if args.scope in ("core", "app", "all"):
        rust(args.scope)
    if args.scope in ("windows", "all"):
        windows()
    if args.scope in ("boot", "all"):
        boot(args.ovmf.resolve())


if __name__ == "__main__":
    main()
