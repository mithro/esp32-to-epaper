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
it draws one of three runs. The first starts by itself, and **BOOT** starts the
next one once a run has finished, or the same one again after a fault.

| Run | Pictures |
|---|---|
| Full-length drive | One scene 6 times with no clearing. The first two try two ways to get a longer drive, and the rest use the way that worked |
| Same picture | One scene 5 times with no clearing, at the panel's normal drive |
| Clear and redraw | Three times a clear and then the colours, with the bars moved each time. Then the last picture again, telling the panel that it is 4 degrees C cooler than it measures |

The panel picks its drive waveform by its own temperature reading, and a warmer
reading picks a shorter one. The two ways to get a longer drive are:

1. Forcing the temperature to 25 degrees C with registers 0xe0 and 0xe5. Related
   controllers have these, but this one's datasheet doesn't list them, so they may
   do nothing. If the refresh takes longer than 18 s, they worked.
2. Lowering the frame rate from 50 to about 17 Hz with register 0x30, which makes
   every pulse of the waveform three times as long.

The panel sleeps for 180 s after each picture, because Waveshare asks for at least
that long between refreshes, so the first run takes about 20 minutes. The log then
repeats the refresh time of each picture every 10 s. After a restart caused by a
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
esptool --chip esp32c3 --port $PORT write-flash 0 firmware/prebuilt/epaper-test-0.4.0-esp32c3.bin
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
    ../prebuilt/epaper-test-0.4.0-esp32c3.bin
```

`panel/tests/waveshare.trace` is a recording of the bytes Waveshare's driver
sends, made by `scripts/trace_waveshare.py`.

## Results

| Date | Version | Board | Result |
|---|---|---|---|
| 2026-12-25 | 0.1.0 | ESP32-C3 rev v0.4 | Picture drawn, refresh 11.4 s. Blue looked black and the colours were pale |
| 2026-12-25 | 0.2.0 | Same | All 7 pictures drawn, each refresh 11.4 s. Setting the panel's temperature 4 degrees C lower didn't change that |
| 2026-12-25 | 0.3.0 | Same | All 5 pictures drawn, each refresh 11.4 s |
| 2026-12-25 | 0.4.0 | Same | Neither way gave a longer drive: 11.4 s with the temperature forced to 25 degrees C and with the 17 Hz frame rate. Blue was visible by the end of this run |

Waveshare gives 33 to 35 s for a refresh, but this panel took 11.4 s every time,
whatever the settings. So the slower frame rate and the forced temperature don't
work here as described above. Blue came back after about 18 refreshes, which fits
a panel that needed exercise after years in storage, though that isn't proven.
