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
- `modifierHash` (Hash): Name key of a map-marker modifier. Common examples include 0xB946AEF0, 0x9EA8A46C, 0x23380028, 0xFED1B8D0, 0xDA6ED3E2, 0x8D801BE2, 0x9573EE81, 0x291894AD, 0x52521B55, 0x5CB9A684, 0x589CBAB2, 0xC45132D4.

## Returns

True if the marker was found, including when it already had the modifier.

## Notes

Client only. Tried in the game on 24/12/2026. An unknown name is accepted without a word: check yours in [values.md](../../values.md).

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(BlipAddModifier(blip, modifierHash))
```

See also: DoesBlipExist, RemoveBlip, SetBlipSprite, BlipAddForStyle
