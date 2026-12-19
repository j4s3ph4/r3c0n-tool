#!/usr/bin/env python3
"""Compatibility launcher for the Rust R3C0N-TOOL CLI.

The supported application is the Rust binary named r3c0n. This shim
forwards arguments without a shell and never evaluates user-provided input.
"""
import shutil
import subprocess
import sys


def main() -> int:
    executable = shutil.which("r3c0n")
    if executable is None:
        print(
            "R3C0N-TOOL is now maintained as a Rust CLI. "
            "Install it with install.sh (Unix/Termux) or install.ps1 (Windows), "
            "then run r3c0n.",
            file=sys.stderr,
        )
        return 127

    try:
        return subprocess.run([executable, *sys.argv[1:]], check=False).returncode
    except OSError as error:
        print(f"Could not start r3c0n: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
