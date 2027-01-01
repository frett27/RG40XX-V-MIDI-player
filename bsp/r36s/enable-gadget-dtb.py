#!/usr/bin/env python3
"""Enable the R36S OTG port and leave it in dual role.

The stock tree leaves the OTG PHY disabled. Host mode is needed for a
MIDI adapter. Peripheral mode is needed for a laptop cable.
"""

import pathlib
import re
import subprocess
import sys
import tempfile


def patch(dts: str) -> str:
    dts, n = re.subn(
        r"(otg-port \{.*?status = )\"disabled\";",
        r'\1"okay";',
        dts,
        count=1,
        flags=re.S,
    )
    if n != 1:
        raise SystemExit("otg-port status not found")
    if 'usb@ff300000 {' not in dts or 'dr_mode = "otg";' not in dts:
        raise SystemExit("usb@ff300000 dr_mode otg not found")
    return dts


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(f"usage: {sys.argv[0]} DTC DTB")
    dtc, dtb = sys.argv[1], pathlib.Path(sys.argv[2])
    dts = subprocess.check_output(
        [dtc, "-I", "dtb", "-O", "dts", "-q", str(dtb)], text=True
    )
    patched = patch(dts)
    with tempfile.NamedTemporaryFile("w", suffix=".dts", delete=False) as tmp:
        tmp.write(patched)
        name = tmp.name
    subprocess.check_call([dtc, "-I", "dts", "-O", "dtb", "-q", "-o", str(dtb), name])
    pathlib.Path(name).unlink()
    print(f"patched {dtb}")


if __name__ == "__main__":
    main()
