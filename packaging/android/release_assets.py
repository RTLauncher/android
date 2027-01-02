#!/usr/bin/env python3
"""Require every release architecture APK before publishing."""
import argparse
from pathlib import Path

from build_apk import LAUNCHER_NAME, ROOT

RELEASE_ABIS = ("arm64-v8a", "armeabi-v7a", "x86_64", "x86")


def apk_name(version, abi):
    version = version.removeprefix("v")
    return f"{LAUNCHER_NAME}-v{version}_{abi}.apk"


def prepare(folder, version, abis=RELEASE_ABIS):
    version = version.removeprefix("v")
    missing = [abi for abi in abis if not (folder / apk_name(version, abi)).is_file()]
    if missing:
        raise ValueError("Missing release APKs: " + ", ".join(missing))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "target/android")
    parser.add_argument("--arm64-only", action="store_true")
    args = parser.parse_args()
    abis = ("arm64-v8a",) if args.arm64_only else RELEASE_ABIS
    try:
        prepare(args.output, args.version, abis=abis)
    except ValueError as error:
        parser.exit(1, str(error) + "\n")
