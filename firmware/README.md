# Test firmware

Checks the wiring, draws the seven colours several times, puts the panel to sleep
and reports the result. Written in Rust with
[esp-hal](https://github.com/esp-rs/esp-hal). The host tests show that it sends
exactly the bytes that Waveshare's own `epd5in65f.py` sends.

| Folder | What it holds |
|---|---|
| `panel/` | The panel driver and the test picture. No hardware code, so it is tested on a computer |
| `esp32c3/` | The firmware for the ESP32-C3 SuperMini |
| `prebuilt/` | A built image: bootloader, partition table and firmware in one file, for address 0 |

## What it does

It checks that something is driving the BUSY wire, and stops there if not. Then
it draws one of two runs:

| Run | Pictures | Starts |
|---|---|---|
| Same picture | The colours 5 times in a row with no clearing between them | By itself |
| Clear and redraw | Three times a clear and then the colours, with the bars moved each time. Then the last picture again, telling the panel that it is 4 degrees C cooler than it measures | With the BOOT button, once the first run has finished |

The panel picks its drive waveform by temperature, so that last picture shows
whether the choice limits the colours.

The panel sleeps for 180 s after each picture, because Waveshare asks for at least
that long between refreshes. The runs take about 13 and 20 minutes. The log then
repeats the refresh time of each picture every 10 s. **BOOT** starts the other run
after a finished one, or the same one after a fault. After a restart caused by a
crash or a weak supply nothing is drawn until BOOT is pressed.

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
esptool --chip esp32c3 --port $PORT write-flash 0 firmware/prebuilt/epaper-test-0.3.0-esp32c3.bin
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
    ../prebuilt/epaper-test-0.3.0-esp32c3.bin
```

`panel/tests/waveshare.trace` is a recording of the bytes Waveshare's driver
sends, made by `scripts/trace_waveshare.py`.

## Results

| Date | Version | Board | Result |
|---|---|---|---|
| 2026-12-25 | 0.1.0 | ESP32-C3 rev v0.4 | Picture drawn, refresh 11.4 s. Blue looked black and the colours were pale |

Waveshare gives 33 to 35 s for a refresh. The panel's controller, a UC8159 by the
driver used for the same panel in Pimoroni's Inky Impression, holds a waveform for
each of ten temperature ranges. A warm panel or a wrong temperature reading could
therefore explain the short refresh, though this isn't confirmed.
