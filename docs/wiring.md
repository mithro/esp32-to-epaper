# Wiring

The screen board has its own driver parts, so its 8-wire cable goes straight to
the ESP32 or the Pi. Waveshare's e-Paper Driver HAT and ribbon adapter are not
needed.

The colours are those of the cable that came with the screen. Check each wire
against the printing beside the plug before powering anything, and wire it with
the power off.

| Signal | Wire | ESP32-C3 SuperMini | Raspberry Pi header pin | Full-size ESP32 (Waveshare's choice) |
|---|---|---|---|---|
| VCC | Grey | 3.3 | 1 (3.3 V) | 3V3 |
| GND | Brown | G | 6 | GND |
| DIN | Blue | GPIO 3 | 19 (GPIO 10, MOSI) | GPIO 14 |
| CLK | Yellow | GPIO 4 | 23 (GPIO 11, SCLK) | GPIO 13 |
| CS | Orange | GPIO 5 | 24 (GPIO 8, CE0) | GPIO 15 |
| DC | Green | GPIO 6 | 22 (GPIO 25) | GPIO 27 |
| RST | White | GPIO 7 | 11 (GPIO 17) | GPIO 26 |
| BUSY | Purple | GPIO 10 | 18 (GPIO 24) | GPIO 25 |

- The Pi pins are the ones in Waveshare's manual, so its examples run unchanged.
- The SuperMini GPIOs were chosen for this project. They avoid 2, 8 and 9, which
  the chip reads as it starts, and 20 and 21, its serial port.
- Use the 3.3 V pin, not 5 V, so the screen and the ESP32's signals are at the
  same voltage.
- Leave the BS link on the screen board at 0 (4-line SPI).

![Screen to ESP32-C3 SuperMini](images/wiring-esp32-c3-supermini.svg)

![Screen to Raspberry Pi Zero](images/wiring-pi-zero.svg)
