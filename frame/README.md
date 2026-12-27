# Printable frame for the screen

A flat 3D printed frame for the Waveshare 5.65inch e-Paper Module (F), with the ESP32-C3 SuperMini behind the screen, USB-C out of the
side, and a separate desk stand. Designed 2026-12-27. All sizes are in millimetres.

> [!WARNING]
> **Not yet printed or test fitted.** The sizes come from published drawings and photos. Measure the parts listed
> below before you print, and have someone check the first print before you rely on it, above all on a wall.

| Assembled | Exploded |
|---|---|
| ![The frame on its stand](images/epaper-frame-assembled.png) | ![The frame, taken apart](images/epaper-frame-exploded.png) |
| ![The frame from behind](images/epaper-frame-back.png) | ![The ESP32 on the back cover](images/epaper-frame-inside.png) |

| | |
|---|---|
| Outside size | 161.7 wide, 112.2 high, 11.0 deep, without the stand |
| What sets the depth | the 5.5 tall cable connector on the back of the screen's board |
| What sets the width | the cable's plug and bend beside the board, with the other side matched to it |
| USB-C | on the left, seen from the front |
| Screws | 4 countersunk M3 x 8 |
| On a wall | 2 keyholes, 80 apart |

The front covers the glass by 4.85 at the sides, 4.2 at the top and 8.7 at the bottom, which leaves 0.4 around the
picture. It is meant to stay 0.3 clear of the glass.

## Measure these first

Most important first. The names are the sizes in `source/`.

1. **Front of the glass to the front of its board:** 1.2 assumed, 0.91 of glass plus tape. **More than 1.5 would press on the
   glass.** `stack` in `epd.part.txt`.
2. **Cable connector, height above the board:** 5.5 assumed, with 0.5 to spare. `conn_h` in `epd.part.txt`, and raise
   `behind` in `front.part.txt` by as much.
3. **Cable connector, how far it sticks out past the board's edge:** 4 assumed. `conn_out` in `epd.part.txt`.
4. **ESP32 board thickness, and how far the USB socket sticks out:** 1.0 and 1.5 assumed. `pcb_t` and `usb_out` in
   `esp32.part.txt`.

## Assumptions

- The ESP32 has right angle pin headers on the side of its USB socket, pointing out over both long edges, and the pins'
  tails under the board are trimmed to about 1. For untrimmed tails, or headers on the underside, set `under` to 2.8 in
  `esp32.part.txt` and add 1.3 to `behind`.
- The brass standoffs in the corners of the screen's board come off.

## Printing

PLA, 0.2 layers, 3 walls, 20 to 30 % infill, no supports. The STL and 3MF files are turned the right way: the front frame
lies face down, the back cover outside down, and the stand is on its end. The bed has to be at least 165 wide.

| | |
|---|---|
| `epaper-frame.3mf` | all three parts, laid out |
| `epaper-front-frame.stl`, `epaper-back-cover.stl`, `epaper-desk-stand.stl` | one part each |
| `*.step` | the same parts, for other CAD programs |
| `source/` | the design as text, in the Partdown CAD language |

## Putting it together

1. Unplug USB. Take off the corner standoffs. Put insulating tape over the eight unused holes near the board's edge, because the ESP32
   sits over them.
2. Lay the front frame face down and lower the screen's board onto the four pins. Hold it by the board, not by the glass
   or the ribbon.
3. Tuck the antenna end of the ESP32 under the two catches on the back cover, then lower the USB end behind its small
   tongue. Push its plugs on, and run the cable across the top half of the board, where there are no parts.
4. Close the cover and fit the four screws gently. They only clamp the corners of the board.

The BOOT and RST buttons can't be reached with the cover on.

## Checked in the model

- No parts collide, including the plugs, the bend of their wires and a 12.35 x 6.5 USB-C plug. The cover presses on the
  board's corners by 0.1 on purpose.
- The STL and 3MF meshes are watertight, and need no supports in the direction above.
- Not modelled: the loose wires between the two boards, strength and heat.

## Where the sizes come from

| Size | Value | Source |
|---|---|---|
| Board, holes, unused pads | 138.5 x 100.5; holes of 3.0, 2.5 from the edges | [Waveshare's size drawing](https://www.waveshare.com/5.65inch-e-paper-module-f.htm) |
| Glass, picture, borders | 125.4 x 99.5 x 0.91; 114.9 x 85.79; 5.25 at the sides, 4.60 at the top, 9.11 at the bottom | [Waveshare's specification](https://files.waveshare.com/upload/7/7a/5.65inch_e-Paper_%28F%29_Sepecification.pdf), section 4 |
| Glass centred on its board | | assumed |
| Board thickness, tape thickness | 1.6; 0.29 | assumed |
| Cable connector height | 5.5 | [JST PH](https://cdn.sparkfun.com/assets/0/e/f/7/2/ePH.pdf). That it is this type is inferred from the photo |
| Cable connector position, width, overhang | centre 48.5 from the top; 21.4; 4 | scaled from `scripts/img/screen_back.jpg` |
| Parts on the back of the board | up to 3.5 high | positions from the photo, heights guessed |
| ESP32 board, pin rows | 22.5 x 18; 15.24 | SuperMini drawing on mischianti.org. espboards.dev gives 22.52 x 18 |
| ESP32 USB overhang | 1.5 | scaled from the same drawing |
| ESP32 board thickness, USB height | 1.0; 3.25 | assumed |
| Right angle header | 1.5 to the body, 2.54 body, 6.0 pin | Würth 61301011021 data sheet |
| Plugs on the pins, USB-C plug | 14; 12.35 x 6.5 | typical values, no source |
