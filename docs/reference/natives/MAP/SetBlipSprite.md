---
name: SetBlipSprite
kind: native
category: MAP
status: stable
confidence: strong
---

# SetBlipSprite

Changes the icon of a map marker.

```lua
SetBlipSprite(blip: integer, spriteHash: Hash, spriteOption: boolean = false): void
```

## Parameters

- `blip` (integer): Handle of an existing blip. The update can be queued.
- `spriteHash` (Hash): Icon hash. Zero leaves the blip unchanged.
- `spriteOption` (boolean, false by default): True also sets the name from the icon hash. Use false to keep a custom name.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. Unlike the previous game, the icon is a hash, not a number.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
SetBlipSprite(blip, 'blip_ambient_american_football')
```

See also: BlipAddForCoords, DoesBlipExist, SetBlipNameFromTextFile, ClearBlip, RemoveBlip
