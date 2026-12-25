# Test firmware

Checks the wiring, draws one test picture in all seven colours, puts the panel
to sleep and reports the result. Written in Rust with
[esp-hal](https://github.com/esp-rs/esp-hal).

**Not yet run on hardware.** The host tests show that it sends exactly the bytes
that Waveshare's own `epd5in65f.py` sends.

| Folder | What it holds |
|---|---|
| `panel/` | The panel driver and the test picture. No hardware code, so it is tested on a computer |
| `esp32c3/` | The firmware for the ESP32-C3 SuperMini |
| `prebuilt/` | A built image: bootloader, partition table and firmware in one file, for address 0 |

## What it does

1. Checks that something is driving the BUSY wire. If not, it stops there.
2. Draws the test picture. The panel flashes through its colours for about 35 s.
3. Switches the panel off, puts it to sleep, and repeats the result every 10 s.

It doesn't refresh again by itself, because Waveshare asks for at least 180 s
between refreshes. The **BOOT** button draws the next picture (all white, then
the test picture again) and waits out the 180 s first. After a restart caused by
a crash or a weak supply it draws nothing until BOOT is pressed.

| Blue LED | Meaning |
|---|---|
| On | Drawing |
| Short blink every 2 s | Finished, no fault |
| Fast blinking | Fault. The log says which wires to check |

## Writing it to the board

This replaces whatever is on the board, so save that first. Find the port by the
board's MAC address: `ls -l /dev/serial/by-id/` lists an ESP32-C3 as
`usb-Espressif_USB_JTAG_serial_debug_unit_<MAC>-if00`.

```
PORT=/dev/serial/by-id/usb-Espressif_USB_JTAG_serial_debug_unit_<MAC>-if00
esptool --chip esp32c3 --port $PORT read-flash 0 ALL backup.bin
esptool --chip esp32c3 --port $PORT write-flash 0 firmware/prebuilt/epaper-test-0.1.0-esp32c3.bin
```

These are the command names of esptool 5. Version 4 spells them `read_flash` and
`write_flash`.

## Reading the result

Open the same port with any serial terminal, at any speed. The line to look for
starts with `RESULT:`.

## Building

Needs [rustup](https://rustup.rs) and `cargo install espflash --locked`.

```
(cd firmware/panel && cargo test)
cd firmware/esp32c3
cargo build --release
espflash save-image --chip esp32c3 --flash-size 4mb --merge --skip-padding \
    target/riscv32imc-unknown-none-elf/release/epaper-test \
    ../prebuilt/epaper-test-0.1.0-esp32c3.bin
```

`panel/tests/waveshare.trace` is a recording of the bytes Waveshare's driver
sends, made by `scripts/trace_waveshare.py`.
