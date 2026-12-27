# Waveshare 5.65inch e-Paper Module (F)

Read from the boards on 2026-12-25.

| Front | Back |
|---|---|
| ![The screen from the front](images/screen-front.png) | ![The screen from the back](images/screen-back.png) |

Photos: Waveshare.

| Part | What it is | Read from |
|---|---|---|
| 5.65inch e-Paper Module (F) | The screen on its own driver board. 7 colours, 600 x 448 pixels | Board printing |
| Panel AC057TC1 | The bare screen, joined by a 24-way ribbon | Ribbon label |
| e-Paper Driver HAT Rev2.1 | A Raspberry Pi add-on board for driving bare Waveshare screens. Not needed here | Board printing |
| e-Paper Adapter | A small joiner for lengthening a bare screen's ribbon (purpose inferred). Not needed here | Board printing |

Bought in January 2021. The pull tab and clear film were still on, so it looks
unused (inferred). Waveshare lists it as discontinued.

## Limits from Waveshare's manual

- A full refresh takes up to 35 seconds.
- Leave at least 180 seconds between refreshes, and refresh at least once every 24 hours.
- Put the screen to sleep or cut its power between refreshes. Leaving it powered can damage it permanently.
- Use it at 15 to 35 °C and out of direct sunlight.
- Waveshare gives 6 months as the longest storage time. This one is nearly 6 years old, so test its colours before building anything around it.

## Software

| Software | Supports this screen? | Checked 2026-12-25 |
|---|---|---|
| Waveshare's Python and C examples (Raspberry Pi) | Yes, `epd5in65f` | Source, commit d28b3c4 |
| ESPHome (ESP32, for Home Assistant) | Yes, `waveshare_epaper` model `5.65in-f`, but that component is due to be removed in ESPHome 2027.5.0 and its replacement, `epaper_spi`, has no model named for this screen (it does have `inkplate6color`, a 600 x 448 colour screen, untested here) | Source, commit 7e69d75 |
| Inkycal | No. Its list of supported screens has no 5.65 inch 7-colour model | Source, commit 487f815 |

## Testing it from a Raspberry Pi

On a Pi with SPI turned on, Waveshare's own example draws all seven colours and then clears the screen. It redraws about every 3 seconds plus refresh time, faster than the manual's 180 seconds, so run it once, not in a loop:

    cd e-Paper/RaspberryPi_JetsonNano/python/examples
    python3 epd_5in65f_test.py

It waits on the BUSY wire, so if it hangs, check that wire and the power first.

## Sources

- https://www.waveshare.com/wiki/5.65inch_e-Paper_Module_(F)_Manual
- https://waveshare.com/wiki/E-Paper_Driver_HAT
- https://www.waveshare.com/5.65inch-e-paper-module-f.htm
- https://github.com/waveshareteam/e-paper
- https://www.waveshare.com/wiki/e-Paper_ESP32_Driver_Board
- https://community.home-assistant.io/t/is-waveshare-5-65-inch-7-color-e-paper-working-in-esphome/938671
- https://github.com/mithro/esp32-to-gps
- https://github.com/esphome/esphome
- https://github.com/aceinnolab/inkycal
