# esp32-to-epaper

> [!CAUTION]
> **AI in use, use at own risk.**

A **Waveshare 5.65inch e-Paper Module (F)** (600 x 448 pixels, 7 colours) on an
**ESP32-C3 SuperMini** or a **Raspberry Pi Zero**.

## Status

| Step | State |
|---|---|
| 1. Wiring diagrams | drawn |
| 2. Test firmware for the ESP32-C3 | builds and passes its host tests, **not yet run on hardware** |
| 3. Wiring, firmware and screen confirmed on the bench | not started |
| 4. What the screen will show | not decided |

## Wiring

[docs/wiring.md](docs/wiring.md) has the wire tables.

| ESP32-C3 SuperMini | Raspberry Pi Zero |
|---|---|
| ![Screen to ESP32-C3 SuperMini](docs/images/wiring-esp32-c3-supermini.svg) | ![Screen to Raspberry Pi Zero](docs/images/wiring-pi-zero.svg) |

## Test firmware

![The test picture](docs/images/test-picture.png)

[firmware/README.md](firmware/README.md) says how to build it, write it to the
board and read the result.

## The screen

[docs/screen.md](docs/screen.md) covers the parts, the limits that Waveshare
sets and which software supports the screen.

## Frame

[frame/README.md](frame/README.md) has a 3D printable frame for the screen and the ESP32-C3, 11 mm deep, with a
desk stand. **It has not been printed yet.**

## Regenerating the drawings

The scripts need only [uv](https://docs.astral.sh/uv/):

```
uv run scripts/draw_wiring.py
```

## Licence

Apache 2.0. See [LICENSE](LICENSE). Some pictures are **not covered by it**: two in `scripts/img/`, which the
drawings embed, and the two photos of the screen in `docs/images/`, which are also under the wiring in `frame/images/`.

| Picture | Source |
|---|---|
| `esp32_top.png`, also in `frame/images/wiring-over-back.png` | ProtoSupplies' picture of the ESP32-C3 SuperMini, straightened |
| `pi.png` | A product picture of the Raspberry Pi Zero W, source not recorded |
| `docs/images/screen-front.png`, `screen-back.png` | Waveshare's product pictures of the 5.65inch e-Paper Module (F), cropped |
| `screen_back.jpg` | Own photo of the screen board, straightened and cut out |

Replace the first two with own photos before making this repository public.
