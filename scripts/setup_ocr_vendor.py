#!/usr/bin/env python3
"""One-time vendor setup for the Rust shutcm-ingest captcha OCR.

Produces (all gitignored except the charset JSON):
  models/ddddocr_common_old.onnx  ddddocr DEFAULT captcha model (~13 MB);
                                  common.onnx is the BETA model and pairs with
                                  a different charset — do not substitute it
  models/ddddocr_charset.json     its default charset (CHARSET_OLD, 8210 entries)
  vendor/onnxruntime/onnxruntime.dll   fresh ORT runtime (ort load-dynamic)

Sources: the locally installed ddddocr Python package (model + charset) and a
pip-downloaded onnxruntime wheel (China mirror). The local onnxruntime install
is broken on this machine, hence the fresh DLL from the wheel.

Usage: python -X utf8 scripts/setup_ocr_vendor.py [--force]
"""
import argparse
import importlib.util
import json
import pathlib
import shutil
import subprocess
import sys
import zipfile

sys.stdout.reconfigure(encoding="utf-8")
ROOT = pathlib.Path(__file__).resolve().parent.parent


def find_ddddocr() -> pathlib.Path:
    """Locate the ddddocr package dir WITHOUT importing it (its __init__ pulls
    in the broken local onnxruntime)."""
    import site
    candidates = []
    for base in site.getusersitepackages(), *site.getsitepackages():
        candidates.append(pathlib.Path(base) / "ddddocr")
    for p in candidates:
        if (p / "common_old.onnx").exists() and (p / "charsets.py").exists():
            return p
    sys.exit("ddddocr package with common_old.onnx not found; pip install ddddocr first")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--force", action="store_true", help="re-vendor even if files exist")
    args = ap.parse_args()

    pkg = find_ddddocr()
    print("ddddocr package:", pkg)

    models = ROOT / "models"
    models.mkdir(exist_ok=True)
    onnx = models / "ddddocr_common_old.onnx"
    charset = models / "ddddocr_charset.json"
    dll = ROOT / "vendor" / "onnxruntime" / "onnxruntime.dll"

    if args.force or not onnx.exists():
        shutil.copyfile(pkg / "common_old.onnx", onnx)
    print("model:", onnx, onnx.stat().st_size, "bytes")

    if args.force or not charset.exists():
        # pure data module, loaded standalone
        spec = importlib.util.spec_from_file_location("ddddocr_charsets", pkg / "charsets.py")
        charsets = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(charsets)
        # charset_manager: default (old=False, beta=False) uses CHARSET_OLD
        cs = getattr(charsets, "CHARSET_OLD")
        charset.write_text(json.dumps(cs, ensure_ascii=False), encoding="utf-8")
    print("charset entries:", len(json.loads(charset.read_text(encoding="utf-8"))))

    if args.force or not dll.exists():
        dl = ROOT / "_scratch" / "_ort_wheel"
        dl.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [sys.executable, "-m", "pip", "download", "onnxruntime", "--no-deps", "-d", str(dl)],
            check=True,
        )
        whl = sorted(dl.glob("onnxruntime-*.whl"))[-1]
        with zipfile.ZipFile(whl) as z:
            names = [n for n in z.namelist() if n.endswith("onnxruntime.dll")]
            if not names:
                sys.exit(f"no onnxruntime.dll inside {whl}")
            dll.parent.mkdir(parents=True, exist_ok=True)
            dll.write_bytes(z.read(names[0]))
    print("vendor dll:", dll, dll.stat().st_size, "bytes")
    print("done — cargo build && shutcm-ingest ocr <captcha.png> to verify")


if __name__ == "__main__":
    main()