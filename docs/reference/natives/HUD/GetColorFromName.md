---
name: GetColorFromName
kind: native
category: HUD
status: stable
confidence: verified
---

# GetColorFromName

Gets the red, green, blue and alpha components of a named color, each from 0 to 255.

```lua
GetColorFromName(colorHash: Hash): (integer, integer, integer, integer)
```

## Parameters

- `colorHash` (Hash): The colour, by its name or its hash: [interface-colours.md](../../interface-colours.md) has the 322 of them, for example "color_wanted", the red of the wanted level.

## Returns

- `red` (integer): Red from 0 to 255.
- `green` (integer): Green from 0 to 255.
- `blue` (integer): Blue from 0 to 255.
- `alphaByte` (integer): Opacity from 0 to 255.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the red of the wanted level
local red, green, blue, alpha = GetColorFromName('color_wanted')
print(red, green, blue, alpha)
```

See also: DrawRectRt, SetLightsColorForEntity
