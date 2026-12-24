# macca-admin-menu

The admin menu of Macca: a list, driven with the keyboard, the mouse or a gamepad. It is a Lua resource with a web page in Svelte, given as an example: use it as it is, or
read it to make your own. It speaks English and French: each player reads it in the language of their launcher.

## Using it

| Keyboard | Gamepad | |
|---|---|---|
| **F6** | **hold RB, then D-pad left** | opens or closes the menu |
| up, down | D-pad up, down | the line |
| left, right | D-pad left, right | changes a list or a slider, ticks a box |
| Enter | A | opens a level, runs an action |
| Backspace | B | the level before; closes on the first one |
| Tab | | searches in the list: the letters you type filter it |
| F | Y | adds the line to the favorites, or takes it out (vehicles, characters, weapons, places) |
| Esc | | closes |
| Alt (short) | | gives the mouse to the menu, or takes it back |

You keep walking, driving and looking around while it is open. The player changes F6 and the two buttons of the gamepad in the settings of the game.

## What it does

| Section | |
|---|---|
| Player | heal, get up; invincible; invisible |
| Character | become any character of the game, Jason or Lucia, and come back; clothes, haircuts, jewels, make-up, tattoos; body shape |
| Weapons | any weapon; the same ones, dressed as in the game; endless rounds, no reloading; give them all back |
| Vehicles | spawn one; "my car": repair, unbreakable, flip, boost, engine, lights, doors, paint; put away |
| People | a bodyguard, an ally, an enemy, with the character and the weapon you choose |
| World | the time and the weather **of the whole server**; the population |
| Police | your stars; never wanted; the most stars allowed on the server |
| Teleport | forward, up; the named places of the map, by category or as favorites, with every address; ten places the server remembers |
| Camera and interface | free camera; hide the display of the game |
| Players | go to one, bring them, heal, freeze, kick, ban with a reason and a duration |
| Resources | those of the server: start, stop, restart, read the folder again |
| Developer | your position, what you look at (model, numbers, place); turn scripts of the game off |

The time, the weather and the police go through `macca-world`, which tells every player: without it, these lines do nothing.

## Who can open it

Nobody, except those the server gives the right to: `command.adminmenu`, in its `permissions.cfg`. The server checks it each time the menu opens, and again for each action
that is its own.

| Line of `permissions.cfg` | Effect |
|---|---|
| `add_ace group.admin command allow` | the group has every command, the menu too |
| `add_ace group.mod command.adminmenu allow` | this group has the menu, without the other commands |
| `add_principal identifier.macca:<identifier> group.admin` | this player is in the group |

A player without the right is told so in the game, and the log of the server keeps it. Each line of Players and Resources also asks for its own right
(`command.kick`, `command.ban`, `command.restart`...): it does not show without it, and the log keeps who used it.

## Settings

`bootstrap/sh_main.lua`: the key, the two buttons of the gamepad, the distances of the teleport, the number of places, the right.

The places are kept in `places.json`, next to the manifest. The favorites and the recent ones stay on the PC of each player.

## Add a line

Each file of `modules/` puts its levels in `Levels`:

```lua
Levels.garage = function(argument)
    return {
        title = 'Garage',
        subtitle = 'My own',
        items = {
            { label = 'Horn', description = 'A short one.', action = function() return 'Beep!' end },
        },
    }
end
```

A level opens with `submenu = 'garage'`, or `'garage:argument'`. A section of the first level goes at the top of `bootstrap/cl_main.lua`.

| Field | Meaning |
|---|---|
| `type` | `button` (default), `checkbox`, `list`, `slider`, `separator` |
| `label`, `description` | the text of the line; the one below the list, when the line is chosen |
| `trailing` | a text on the right of a button |
| `swatch` | a colour on the right, `'#rrggbb'` |
| `disabled` | the line shows, turned off: say why in its description |
| `value` | `checkbox`: a boolean; `list`: the rank, from 1, or 0 for none; `slider`: the value |
| `options` | `list`: `{ { label = '...' }, ... }` |
| `min`, `max`, `step` | `slider` |
| `submenu` | the level it opens |
| `action`, `change` | `function(value) return 'message' end`: when it is chosen, or when it changes. The message shows below the menu |
| `favorite` | the key of the favorite: F and Y add it or take it out |
| `keywords` | more words for the search |

The level is built again after each action. `Refresh(ms)` reads it again a little later, `Announce(text)` tells what ends afterwards, and `Keep(name, function)` sets
something again every second, when the game loses it.

## Its texts

English is written in the code, inside `T('...')`. The other languages are in `locales/`, a file each: `fr.lua` has every text of the menu and of its page. To add one, copy that file
under the two letters of the language (`de.lua`), change those two letters inside, and translate the right-hand side. A text without its translation shows in English. The log of
the server follows [`server_locale`](https://github.com/maccax/macca/blob/main/docs/reference/convars/server_locale.md).

The names of the vehicles, characters and weapons come from the game, in English or in French: `GetModelCatalog`.

## Change the page

`cd interface`, `npm install`, then `npm run build`: it writes `web/`, which comes with the resource, so a server does not need Node. `npm run check` checks the types.
