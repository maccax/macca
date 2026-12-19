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

- `colorHash` (Hash): 32-bit identifier of the named colour.

## Returns

- `red` (integer): Red from 0 to 255.
- `green` (integer): Green from 0 to 255.
- `blue` (integer): Blue from 0 to 255.
- `alphaByte` (integer): Opacity from 0 to 255.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local red, green, blue, alphaByte = GetColorFromName(colorHash)
print(red, green, blue, alphaByte)
```

See also: DrawRectRt, SetLightsColorForEntity
