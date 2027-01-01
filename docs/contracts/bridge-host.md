# What starts the game, and the bridge

Whatever starts the game (the *host*) loads `macca-bridge.dll`, calls `macca_bridge_start(*const BridgeHost) -> bool` before the
game runs, and keeps the `BridgeHost` as long as the process lives. Source: `crates/macca-bridge/src/host_api.rs`.

`false`: nothing is installed. The host speaks another version, the game is not supported, or `macca-game.dll` is missing or
does not fit ([game-access](game-access.md)). The game can go on without multiplayer.

## Version 1

| Field | What the host lends |
|---|---|
| `version` | 1 |
| `image_base`, `image_size` | where the game is in memory |
| `on_frame(f)` | calls `f` once per frame, on the main thread of the game; null: the bridge does it by itself |
| `world_ready() -> bool` | the first frame of the world has passed; null: the bridge sees it by itself |
| `on_end(request, before_suspend)` | at the end of the game: `request` as soon as it starts, `before_suspend` before it is suspended |
| `quit_game()` | closes the game as its window would |

## Version 2

The fields of version 1, then:

| Field | What the host lends |
|---|---|
| `image(slot, address, len)` | puts a picture over the game (null address: removes it): 0 for the pages, 1 above everything (the console) |
| `on_input(handler)` | gives the bridge each key, and the mouse when it took it; `handler` answers true if it keeps the input |
| `take_input(keyboard, mouse, cursor)` | what the bridge takes; the game no longer receives it |
| `keep_keys(mask)` | 256 bits: the keys the game no longer receives |
| `picture_size() -> u64` | the size of the picture shown (width in the high 32 bits) |
| `game_window() -> isize` | the window of the game |
| `home_screen() -> bool` | the game is at its first screen |

With a host of version 1, the bridge runs without console or pages.

**A picture**: a 64-byte header, then premultiplied BGRA pixels. Header: 0 `MNUI`, 4 version, 8 width, 12 height, 16 picture
number (u64, odd while it is written), 24 row pitch, 28 empty, 32 and 36 the rows that changed (first, end), 40 "to stretch" (version 5), 44 where
the table of tiles starts, from the start of the picture (0: none), 48 and 52 the width and the height of a tile, in pixels (256 and 16). Once `image` has
returned, the host no longer reads the old memory.

The table comes after the pixels. For each tile, row by row, a u64: the number of the picture that changed it last, plus one if it shows
something. The host takes the tiles that changed since the picture it holds, even if it missed some in between, and only draws those that show
something. The rows that changed are only good for a host that holds the picture just before; else it takes the whole picture. A host that does not read
the table works as before.

**An input** (`#[repr(C)]`): `kind` (1 key down, 2 key up, 3 character, 4 mouse moved, 5 button down, 6 button up, 7 wheel), `code`,
`native`, `x`, `y`, `dx`, `dy` (120 per notch), `flags` (1 Shift, 2 Ctrl, 4 Alt, 8 system, 16 repeated).

## Version 3

The fields of version 2, then:

| Field | What the host lends |
|---|---|
| `population(peds, traffic, parked)` | the server's densities, from 0 to 1.5: people and scenarios, traffic, parked vehicles. They multiply what the game's density readers return, after the "ThisFrame" natives and the scripts, until the process ends. Before the first call: the starting density (`MACCA_POPULATION`, 1 in multiplayer). |

Since 0.8.5, the bridge sets these densities by itself. It only calls this field to put those of the host back to 1, which would otherwise
multiply its own. A host with no crowd setting may give a function that does nothing.

**The version**: the bridge exports `macca_bridge_host_versions() -> u32`, the highest version it reads (9). The host reads it
before `macca_bridge_start` and gives at most that one; without this function (an older bridge), it gives version 2.

## Version 4

No new field. `take_input` also accepts the cursor shape 4, "none": the pointer is hidden over a page that asks for it
(`cursor: none`), for example while the player uses a controller. An older host keeps showing the arrow.

## Version 5

No new field. A picture may be smaller than the one of the game and still cover all of it: the word at 40 of its header is
then 1, and the host enlarges it (bilinear). The bridge uses it for web pages, painted at the size of the window when the
picture of the game is larger; their size in points does not change. With an older host, the bridge paints at full size.

## Version 6

The same fields. `on_input` receives two more kinds, for the shortcuts of the resources: 8 (a button of the gamepad or of the mouse
goes down) and 9 (it goes up), even when the bridge took nothing. The game receives it too, and the answer of `handler` does not
count. `code`:

- the gamepad: `0x100` plus the rank of the button (menu, view, A, B, X, Y, up, down, left, right, LB, RB, left stick, right stick
  from 0 to 13; LT and RT are 16 and 17, pressed at half travel). Only a real gamepad, never one imitated by the keyboard;
- the mouse: the Windows code of the button (1, 2, 4, 5, 6), while the window of the game is in front.

A host that opens its own menu releases everything. A host that only lends an older version may send these two kinds too: the bridge
takes them from any host. Without them, `RegisterKeyMapping` only works for the keyboard.

## Version 7

The fields of version 3, then:

| Field | What the host lends |
|---|---|
| `world_shapes(vertices, count)` | the shapes that scripts draw in the world (`DrawLine`, `DrawSphere`...): three vertices per triangle, 49,152 vertices at most, kept until the next call; no vertex: nothing more. A vertex is 16 bytes: three `f32` in world coordinates, then red, green, blue and opacity. The host draws them between the scene and the interface, with the camera and the depth of the same frame; without these (pause menu, loading screen), it draws nothing. |

With an older host, the shapes are not seen.

The wheel (kind 7) may be given even when the bridge did not take the mouse: scripts read it in game.

## Version 8

The same fields. The answer of `handler` counts for a button of the gamepad that goes down (kind 8, `0x100` and above): true, and the
game does not receive this button while it is held. The bridge uses it while the player types a text with the gamepad
(`DisplayOnscreenKeyboard`).

For every version: a key held when the bridge gives the keyboard back stays with the bridge until it goes up. The Escape that closes a page
then does not open the pause menu behind it.

With an older host, the game also receives the buttons during the typing. The layer turns its controls off, except the pause menu.

## Version 9

The fields of version 7, then:

| Field | What the host lends |
|---|---|
| `pad_axes(out)` | writes six `f32`: the sticks of the gamepad (left then right, x then y, from -1 to 1, up is positive) and its triggers (from 0 to 1), as last read, whatever the gamepad; zero everywhere while the host shows its own menu |

The bridge uses it for the pages (`navigator.getGamepads()`). With an older host, it reads the gamepad of Windows (XInput).

How a launcher is added to Macca, and what it receives: [launcher](launcher.md).
