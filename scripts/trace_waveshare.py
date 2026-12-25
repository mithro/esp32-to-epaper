#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow"]
# ///
"""Record the bytes that Waveshare's own epd5in65f.py sends, without hardware.

Usage: uv run scripts/trace_waveshare.py E_PAPER_CHECKOUT > firmware/panel/tests/waveshare.trace

E_PAPER_CHECKOUT is a clone of github.com/waveshareteam/e-Paper. One line per
event: "C xx" a command, "D xx" a data byte, "F xx n" n equal data bytes,
"R 0|1" the reset wire, "B 0|1" a wait for BUSY to reach that level.
"""

import importlib
import pathlib
import sys
import types

lib = pathlib.Path(sys.argv[1]) / "RaspberryPi_JetsonNano/python/lib/waveshare_epd"
pkg = types.ModuleType("waveshare_epd")
pkg.__path__ = [str(lib)]
cfg = types.ModuleType("waveshare_epd.epdconfig")
cfg.RST_PIN, cfg.DC_PIN, cfg.CS_PIN, cfg.BUSY_PIN = "RST", "DC", "CS", "BUSY"
dc = 0


def write(pin, value):
    global dc
    if pin == "DC":
        dc = value
    elif pin == "RST":
        print("R", value)


def spi(data):
    data = list(data)
    if len(data) > 1 and len(set(data)) == 1:
        print(f"F {data[0]:02x} {len(data)}")
        return
    for byte in data:
        print("D" if dc else "C", f"{byte:02x}")


cfg.digital_write = write
cfg.spi_writebyte = cfg.spi_writebyte2 = spi
cfg.delay_ms = lambda ms: None
cfg.module_init = lambda: 0
cfg.module_exit = lambda: None
pkg.epdconfig = cfg
sys.modules["waveshare_epd"] = pkg
sys.modules["waveshare_epd.epdconfig"] = cfg

epd = importlib.import_module("waveshare_epd.epd5in65f").EPD()
epd.ReadBusyHigh = lambda: print("B 1")
epd.ReadBusyLow = lambda: print("B 0")
epd.init()
epd.display([0x11] * (600 * 448 // 2))
epd.sleep()
