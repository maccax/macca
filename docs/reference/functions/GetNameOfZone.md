---
name: GetNameOfZone
kind: function
category: PATH
status: stable
confidence: verified
---

# GetNameOfZone

Gives the area around a position: the neighbourhood, else the city, else the sector.

```lua
GetNameOfZone(x: number, y: number, z: number): string
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.

## Returns

A key for GetLabelText, like 0x66a2e17c, or an empty text at sea.

## Notes

Client only. The keys are those of the game, not the codes of the previous game (AIRP, DOWNT). They are the same for every player, whatever the language. The game gives a name to 26 of its 182 neighbourhoods; elsewhere the city answers. A vector3 can replace x, y and z. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetLabelText(GetNameOfZone(GetEntityCoords(PlayerPedId()))))
```

See also: GetStreetNameFromHashKey, GetLabelText
