#!/usr/bin/env python3
"""Generate verified RTPATCH1 (zlib-compressed bsdiff) binary APK patches.

Format:
  magic      : 8 bytes  ("RTPATCH1")
  new_size   : uint64 LE
  old_sha256 : 32 bytes
  new_sha256 : 32 bytes
  ctrl_len   : uint64 LE
  diff_len   : uint64 LE
  extra_len  : uint64 LE
  ctrl_zlib  : ctrl_len bytes
  diff_zlib  : diff_len bytes
  extra_zlib : extra_len bytes
"""
import argparse
import bz2
import hashlib
import io
import json
import shutil
import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

MAGIC = b"RTPATCH1"
BSDIFF_MAGIC = b"BSDIFF40"


def read_offtint(stream):
    raw = stream.read(8)
    if len(raw) != 8:
        raise ValueError("Truncated bsdiff control record")
    b = bytearray(raw)
    sign = bool(b[7] & 0x80)
    b[7] &= 0x7F
    val = int.from_bytes(b, "little")
    return -val if sign else val


def apply_rtpatch_bytes(old_data: bytes, patch_data: bytes) -> bytes:
    if patch_data[:8] != MAGIC:
        raise ValueError("Invalid RTPATCH1 magic")
    new_size = struct.unpack_from("<Q", patch_data, 8)[0]
    old_hash = patch_data[16:48]
    new_hash = patch_data[48:80]
    ctrl_len, diff_len, extra_len = struct.unpack_from("<QQQ", patch_data, 80)
    off = 104
    if hashlib.sha256(old_data).digest() != old_hash:
        raise ValueError("old_sha256 mismatch")
    ctrl_raw = zlib.decompress(patch_data[off : off + ctrl_len])
    off += ctrl_len
    diff_raw = zlib.decompress(patch_data[off : off + diff_len])
    off += diff_len
    extra_raw = zlib.decompress(patch_data[off : off + extra_len])
    off += extra_len
    if off != len(patch_data):
        raise ValueError("Trailing bytes in RTPATCH1")

    ctrl = io.BytesIO(ctrl_raw)
    diff = io.BytesIO(diff_raw)
    extra = io.BytesIO(extra_raw)
    out = bytearray(new_size)
    old_pos = 0
    new_pos = 0
    old_len = len(old_data)

    while new_pos < new_size:
        add_len = read_offtint(ctrl)
        ext_len = read_offtint(ctrl)
        seek_off = read_offtint(ctrl)
        if add_len < 0 or ext_len < 0:
            raise ValueError("Negative length in patch control block")
        if new_pos + add_len > new_size:
            raise ValueError("Diff block exceeds new_size")
        d = diff.read(add_len)
        if len(d) != add_len:
            raise ValueError("Truncated diff stream")
        for i in range(add_len):
            op = old_pos + i
            ov = old_data[op] if 0 <= op < old_len else 0
            out[new_pos + i] = (ov + d[i]) & 0xFF
        new_pos += add_len
        old_pos += add_len
        if new_pos + ext_len > new_size:
            raise ValueError("Extra block exceeds new_size")
        e = extra.read(ext_len)
        if len(e) != ext_len:
            raise ValueError("Truncated extra stream")
        out[new_pos : new_pos + ext_len] = e
        new_pos += ext_len
        old_pos += seek_off

    if hashlib.sha256(out).digest() != new_hash:
        raise ValueError("new_sha256 mismatch after apply")
    return bytes(out)


def convert_bsdiff_to_rtpatch(old_path: Path, new_path: Path, out_path: Path) -> dict:
    if shutil.which("bsdiff") is None:
        raise RuntimeError("bsdiff binary not found; install package `bsdiff`")
    old_data = old_path.read_bytes()
    new_data = new_path.read_bytes()
    old_sha = hashlib.sha256(old_data).digest()
    new_sha = hashlib.sha256(new_data).digest()

    with tempfile.TemporaryDirectory() as tmp:
        raw_bsdiff = Path(tmp) / "raw.bsdiff"
        subprocess.run(["bsdiff", str(old_path), str(new_path), str(raw_bsdiff)], check=True)
        bs = raw_bsdiff.read_bytes()
        if bs[:8] != BSDIFF_MAGIC:
            raise ValueError("Unexpected bsdiff header")
        ctrl_bz_len, diff_bz_len, new_size = struct.unpack_from("<QQQ", bs, 8)
        if len(new_data) != new_size:
            raise ValueError("bsdiff new_size does not match new APK length")
        off = 32
        ctrl_raw = bz2.decompress(bs[off : off + ctrl_bz_len])
        off += ctrl_bz_len
        diff_raw = bz2.decompress(bs[off : off + diff_bz_len])
        off += diff_bz_len
        extra_raw = bz2.decompress(bs[off:])

        ctrl_z = zlib.compress(ctrl_raw, 9)
        diff_z = zlib.compress(diff_raw, 9)
        extra_z = zlib.compress(extra_raw, 9)

        if (
            zlib.decompress(ctrl_z) != ctrl_raw
            or zlib.decompress(diff_z) != diff_raw
            or zlib.decompress(extra_z) != extra_raw
        ):
            raise ValueError("Zlib stream round-trip verification failed")
        if shutil.which("bspatch") is not None:
            rebuilt_path = Path(tmp) / "rebuilt.apk"
            subprocess.run(["bspatch", str(old_path), str(rebuilt_path), str(raw_bsdiff)], check=True)
            if hashlib.sha256(rebuilt_path.read_bytes()).digest() != new_sha:
                raise ValueError("bspatch round-trip SHA-256 verification failed")

    header = MAGIC + struct.pack("<Q", new_size) + old_sha + new_sha + struct.pack(
        "<QQQ", len(ctrl_z), len(diff_z), len(extra_z)
    )
    patch_bytes = header + ctrl_z + diff_z + extra_z

    out_path.write_bytes(patch_bytes)
    return {
        "old_size": len(old_data),
        "new_size": len(new_data),
        "patch_size": len(patch_bytes),
        "patch_sha256": hashlib.sha256(patch_bytes).hexdigest(),
        "old_sha256": old_sha.hex(),
        "new_sha256": new_sha.hex(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--old", type=Path, required=True)
    parser.add_argument("--new", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--from-version", default="")
    parser.add_argument("--to-version", default="")
    parser.add_argument("--abi", default="")
    parser.add_argument("--max-ratio", type=float, default=0.90)
    args = parser.parse_args()

    info = convert_bsdiff_to_rtpatch(args.old, args.new, args.out)
    ratio = info["patch_size"] / max(1, info["new_size"])
    print(
        f"patch {args.out.name}: {info['patch_size']:,} bytes "
        f"({ratio * 100:.1f}% of {info['new_size']:,} byte APK)"
    )
    if ratio >= args.max_ratio:
        print(f"skipping {args.out.name}: ratio {ratio:.2f} >= {args.max_ratio:.2f}")
        args.out.unlink(missing_ok=True)
        return
    if args.from_version or args.to_version or args.abi:
        info.update(
            {
                "name": args.out.name,
                "from_version": args.from_version.removeprefix("v"),
                "to_version": args.to_version.removeprefix("v"),
                "abi": args.abi,
            }
        )
        meta_path = args.out.with_suffix(".json")
        meta_path.write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
