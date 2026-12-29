#!/usr/bin/env python3
"""Dactile'ın şifreli yedeğini açar.

    python3 geri-yukle.py <yedek klasörü> <site> <anahtar dosyası> <boş klasör>

Yedek klasörü bu dosyanın durduğu yerdir; site `asil` ya da `deneme`.
Yalnızca `age` gerekir (https://age-encryption.org). Var olan bir dosyanın
üstüne yazmaz; her dosyayı açtıktan sonra yedeklendiği haliyle karşılaştırır.
"""

import hashlib
import json
import subprocess
import sys
from pathlib import Path


def open_(path, key):
    return subprocess.run(["age", "-d", "-i", key, str(path)], capture_output=True, check=True).stdout


def main():
    if len(sys.argv) != 5:
        print(__doc__)
        return 2
    repo, name, key, to = Path(sys.argv[1]), sys.argv[2], sys.argv[3], Path(sys.argv[4])
    if to.exists() and any(to.iterdir()):
        print(f"{to} boş değil: boş ya da olmayan bir klasör ver.")
        return 2
    to.mkdir(parents=True, exist_ok=True)
    root = to.resolve()
    index = json.loads(open_(repo / name / "icindekiler.age", key).decode("utf-8", "surrogateescape"))
    bad = 0
    for mark, what in index.items():
        at = (root / what["yol"]).resolve()
        if root not in at.parents:
            print(f"klasörün dışına yazmak istiyor, atlandı: {what['yol']!r}")
            bad += 1
            continue
        try:
            body = open_(repo / name / mark[:2] / f"{mark}.age", key)
        except subprocess.CalledProcessError as e:
            print(f"açılmadı: {what['yol']}: {e.stderr.decode(errors='replace').strip()}")
            bad += 1
            continue
        if hashlib.sha256(body).hexdigest() != what["sha256"]:
            print(f"yedeklendiği gibi değil, yine de yazıldı: {what['yol']}")
            bad += 1
        at.parent.mkdir(parents=True, exist_ok=True)
        at.write_bytes(body)
        at.chmod(0o600)
    print(f"{len(index) - bad} dosya geri yüklendi, {bad} sorun. Yeri: {root}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
