---
name: GetStreetNameFromHashKey
kind: function
category: PATH
status: stable
confidence: verified
---

# GetStreetNameFromHashKey

Gives the name of a street: Peach Palm Drive, Ocean Sound Road...

```lua
GetStreetNameFromHashKey(street: Hash): string
```

## Parameters

- `street` (Hash): A key from GetStreetNameAtCoord.

## Returns

The name, in the language of the player, or an empty text.

## Notes

Client only. The 409 streets of the game have one. GetStreetNameAtCoord only knows the roads around the player, a few hundred metres. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local street, crossing = GetStreetNameAtCoord(GetEntityCoords(PlayerPedId()))
print(GetStreetNameFromHashKey(street), GetStreetNameFromHashKey(crossing))
```

See also: GetStreetNameAtCoord, GetNameOfZone, GetLabelText
