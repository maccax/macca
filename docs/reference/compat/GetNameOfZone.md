---
name: GetNameOfZone
kind: function
category: PATH
status: stable
confidence: verified
---

# GetNameOfZone

Names the district around a place, or its town, or its area.

```lua
GetNameOfZone(x: number, y: number, z: number): string
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.

## Returns

The name, in the language of the player; an empty text at sea.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Unlike the previous game, it returns the name itself, not a label: do not pass it to GetLabelText.

## Example

```lua
local at = GetEntityCoords(PlayerPedId())
print(GetNameOfZone(at.x, at.y, at.z))
```

See also: GetStreetNameFromHashKey
