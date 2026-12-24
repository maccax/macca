---
name: BlipAddStyle
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddStyle

Adds a map style to the specified marker and reports the result.

```lua
BlipAddStyle(blip: integer, styleHash: Hash): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0xBDB63CD4, 0x754DAF0A.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(BlipAddStyle(blip, 'BLIP_STYLE_GARAGE'))
```
