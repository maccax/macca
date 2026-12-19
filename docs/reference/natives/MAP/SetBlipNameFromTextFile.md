---
name: SetBlipNameFromTextFile
kind: native
category: MAP
status: stable
confidence: strong
---

# SetBlipNameFromTextFile

Gives a map marker a name, taken from the texts of the game.

```lua
SetBlipNameFromTextFile(blip: integer, textKey: Hash): void
```

## Parameters

- `blip` (integer): Number of the map marker.
- `textKey` (Hash): Name of a text of the game, or its key.

## Returns

No return value.

## Notes

Client only. Called in game on 19/12/2026 without error. Unlike the previous game, it takes the key of the text, not the text itself. The name is the one the previous game and Red Dead Redemption 2 give to this role; it is not confirmed for this game.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
SetBlipNameFromTextFile(blip, 0x00000000) -- the key of the text
```

See also: BlipAddForCoords, DoesBlipExist, SetBlipSprite, ClearBlip, RemoveBlip
