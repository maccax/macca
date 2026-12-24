---
name: BlipRemoveModifier
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipRemoveModifier

Removes a visual modifier from the marker and reports the result.

```lua
BlipRemoveModifier(blip: integer, modifierHash: Hash): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `modifierHash` (Hash): Name key of a map-marker modifier. Observed examples include 0x9EA8A46C, 0x00000000, 0xB946AEF0, 0x9573EE81, 0x5CB9A684, 0x589CBAB2, 0xC45132D4, 0x72A03928, 0x23380028.

## Returns

The removal operation's boolean result. Zero selects a distinct reset path for an existing marker.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- without its number any more
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
BlipAddModifier(blip, 'BLIP_MODIFIER_COUNTER_7')
print(BlipRemoveModifier(blip, 'BLIP_MODIFIER_COUNTER_7'))
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
