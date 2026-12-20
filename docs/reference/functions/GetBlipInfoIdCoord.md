---
name: GetBlipInfoIdCoord
kind: function
category: MAP
status: stable
confidence: verified
---

# GetBlipInfoIdCoord

Gives the position of a blip.

```lua
GetBlipInfoIdCoord(blip: integer): vector3
```

## Parameters

- `blip` (integer): The blip.

## Returns

Where it is.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetBlipInfoIdCoord(blip))
```

See also: GetBlipCoords
