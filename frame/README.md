# Printable frame for the screen

A flat 3D printed frame for the Waveshare 5.65inch e-Paper Module (F), with the ESP32-C3 SuperMini behind the screen, USB-C out of the
side, and a separate desk stand. Designed 2026-12-28. All sizes are in millimetres.

> [!WARNING]
> **Not yet printed or test fitted.** The sizes come from published drawings and photos. Measure the parts listed
> below before you print, and have someone check the first print before you rely on it, above all on a wall.

| Assembled | Exploded |
|---|---|
| ![The frame on its stand](images/epaper-frame-assembled.png) | ![The frame, taken apart](images/epaper-frame-exploded.png) |
| ![The frame from behind](images/epaper-frame-back.png) | ![The ESP32 on the back cover](images/epaper-frame-inside.png) |

The frame's outline, the ESP32 and the wires, over photos of the screen from the front and from the back:

![Over the front of the screen](images/wiring-over-front.png)

![Over the back of the screen](images/wiring-over-back.png)

| | |
|---|---|
| Outside size | 149.6 wide, 104.5 high, 11.0 deep, without the stand |
| What sets the depth | the 5.5 tall cable connector on the back of the screen's board |
| Around the picture | 20.5 on the right, 13.4 on the left, 6.7 at the top, 11.2 at the bottom |
| What sets those | the cable's plug and bend on the right. On the other three edges, the screen's own board, with 0.4 around it and a 1.6 wall |
| USB-C | on the left, seen from the front |
| Screws | 2 countersunk M3 x 8, on the wide edge. Hooks hold the other side |
| On a wall | 2 keyholes, 80 apart |

The front covers the glass by 4.85 at the sides, 4.2 at the top and 8.7 at the bottom, which leaves 0.4 around the
picture. It is meant to stay 0.3 clear of the glass.

## Measure these first

Most important first. The names are the sizes in `source/`.

1. **Front of the glass to the front of its board:** 1.2 assumed, 0.91 of glass plus tape. **More than 1.5 would press on the
   glass.** `stack` in `epd.part.txt`.
2. **Cable connector, height above the board:** 5.5 assumed, with 0.5 to spare. `conn_h` in `epd.part.txt`, and raise
   `behind` in `front.part.txt` by as much.
3. **Middle of the picture to the middle of the board, sideways:** 0 assumed, and only 0.4 is left around the picture.
   If it is off, move the window by as much with `window_shift` in `front.part.txt`.
4. **ESP32: board thickness and USB socket together, and how far the socket sticks out:** 4.25 and 1.5 assumed. There is 0.25 to spare
   behind the screen's board. `pcb_t`, `usb_t` and `usb_out` in `esp32.part.txt`.
5. **Cable connector, how far it sticks out past the board's edge:** 0.2 assumed. `conn_out` in `epd.part.txt`.

This repository has nothing that rebuilds the parts from `source/`. The text is made for Claude's 3D Builds, so give it to Claude
with your measured sizes, or change the STEP files in another CAD program.

## Assumptions

- The ESP32 has right angle pin headers on the side of its USB socket, pointing out over both long edges.
- The pins' tails under the board are trimmed to about 1. For untrimmed tails, set `under` to 2.3 in `esp32.part.txt` and add 1.3 to `behind`
  in `front.part.txt`.
- The brass standoffs in the corners of the screen's board come off.

## Printing

PLA, 0.2 layers, 3 walls, 20 to 30 % infill, no supports. The STL and 3MF files are turned the right way: the front frame
lies face down, the back cover outside down, and the stand is on its end. The front and the cover are 150 long, and the 3MF puts all three side by side: move them to
separate plates if your bed is smaller than that.

| | |
|---|---|
| `epaper-frame.3mf` | all three parts, laid out |
| `epaper-front-frame.stl`, `epaper-back-cover.stl`, `epaper-desk-stand.stl` | one part each |
| `*.step` | the same parts, for other CAD programs |
| `source/` | the design as text, in the Partdown CAD language |

## Putting it together

1. Unplug USB. Take off the corner standoffs. Put insulating tape over the board where the ESP32 goes, and over the eight
   unused holes near its edge.
2. Lay the front frame face down and lower the screen's board onto the four pins. Hold it by the board, not by the glass
   or the ribbon.
3. Tuck the antenna end of the ESP32 under the two catches on the back cover, then lower the USB end behind its small
   tongue. Push its plugs on, and run the cable across the top half of the board, where there are no parts.
4. Hold the cover 0.5 to 0.9 to the side, away from the USB opening, and lower it. Then slide it towards the USB side, so
   that its three hooks go into the grooves. Don't force it.
5. Fit the two screws gently.

The BOOT and RST buttons can't be reached with the cover on.

## Checked in the model

- No parts collide, including the plugs, the bend of their wires and a 12.35 x 6.5 USB-C plug. The cover presses on the
  board's corners by 0.1 on purpose.
- The cover goes on without a collision when it is held 0.5 to 0.9 to the side.
- The STL and 3MF meshes are watertight, and need no supports in the direction above.
- Not modelled: the loose wires between the two boards, strength and heat.

## Where the sizes come from

| Size | Value | Source |
|---|---|---|
| Board, holes, unused pads | 138.5 x 100.5; holes of 3.0, 2.5 from the edges | [Waveshare's size drawing](https://www.waveshare.com/5.65inch-e-paper-module-f.htm) |
| Glass, picture, borders | 125.4 x 99.5 x 0.91; 114.9 x 85.79; 5.25 at the sides, 4.60 at the top, 9.11 at the bottom | [Waveshare's specification](https://files.waveshare.com/upload/7/7a/5.65inch_e-Paper_%28F%29_Sepecification.pdf), section 4 |
| Glass centred on its board | | within about 0.3, measured on Waveshare's photo of the front |
| Board thickness, tape thickness | 1.6; 0.29 | assumed |
| Cable connector height | 5.5 | [JST PH](https://cdn.sparkfun.com/assets/0/e/f/7/2/ePH.pdf). That it is this type is inferred from the photo |
| Cable connector position, width, overhang | centre 48.5 from the top; 21.4; 0.2 | scaled from [the photo of the back](../docs/images/screen-back.png) |
| Ribbon past the board's edge | 0.6 | the same photo shows less |
| Parts on the back of the board | up to 3.5 high | positions from the photo, heights guessed |
| ESP32 board, pin rows | 22.5 x 18; 15.24 | SuperMini drawing on mischianti.org. espboards.dev gives 22.52 x 18 |
| ESP32 USB overhang | 1.5 | scaled from the same drawing |
| ESP32 board thickness, USB height | 1.0; 3.25 | assumed |
| Right angle header | 1.5 to the body, 2.54 body, 6.0 pin | Würth 61301011021 data sheet |
| Plugs on the pins, USB-C plug | 14; 12.35 x 6.5 | typical values, no source |

The two photos under the wiring are Waveshare's product pictures and are not covered by this repository's licence.
