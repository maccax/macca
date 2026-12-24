---
name: BlipAddModifier
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddModifier

Applies a visual modifier to a map marker. The result indicates that the marker was found.

```lua
BlipAddModifier(blip: integer, modifierHash: Hash): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `modifierHash` (Hash): What it adds, by its name or its hash: [values.md](../../values.md) has the 117 of them, for example "BLIP_MODIFIER_LOCKED" (a padlock) or "BLIP_MODIFIER_COUNTER_7" (the number 7).

## Returns

True if the marker was found, including when it already had the modifier.

## Notes

Client only. Tried in the game on 24/12/2026. An unknown name is accepted without a word: check yours in [values.md](../../values.md).

## Example

```lua
-- a point of the map with the number 7
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
BlipAddModifier(blip, 'BLIP_MODIFIER_COUNTER_7')
```

See also: DoesBlipExist, RemoveBlip, SetBlipSprite, BlipAddForStyle
