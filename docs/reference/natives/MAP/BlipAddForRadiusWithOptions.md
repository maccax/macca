---
name: BlipAddForRadiusWithOptions
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForRadiusWithOptions

Creates a circular blip with the selected style and returns its ID.

```lua
BlipAddForRadiusWithOptions(styleHash: Hash, position: vector3, radius: number, option: boolean = false): integer
```

## Parameters

- `styleHash` (Hash): Blip style hash.
- `position` (vector3): World point to check.
- `radius` (number): Positive search radius.
- `option` (boolean): Option with an unknown effect.

## Returns

Creates a circular blip with the selected style and returns its ID.

## Notes

Client only. Checked in game on 21/12/2026: a round blip that DoesBlipExist recognises.

## Example

```lua
-- a circle of a hundred metres around the player, on the map
print(BlipAddForRadiusWithOptions('BLIP_STYLE_RADIUS', GetEntityCoords(PlayerPedId()), 100.0, true))
```
