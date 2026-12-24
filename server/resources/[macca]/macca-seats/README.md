# macca-seats

Changes seat in a vehicle with the number keys (the row above the letters): **1** the wheel, **2** the seat next to it,
**3** and up the back seats. The seat must exist and be free; nobody leaves the wheel of a moving vehicle.

The synchronization is not in this resource: the bridge tells the server and the other players every new seat, whether it
comes from these keys, another resource or the game, and the server has the last word (a seat another player holds is
refused, and the player goes back to their own). Each server keeps, changes or removes this resource.

| | |
|---|---|
| `bootstrap/sh_main.lua` | `Config.Locale` (`nil`, as delivered: each player reads the language of their launcher; `'en'` or `'fr'`: the same for everyone; `locales/`), `Config.Keys` (the key of each seat, 1 to 9; `nil`: no key, the command stays), `Config.EveryMs` (one change every 500 ms at most) |
| Commands (F8 console) | `seat1` ... `seat9`: the seat with this number (1 is the wheel). The keys run them. |
