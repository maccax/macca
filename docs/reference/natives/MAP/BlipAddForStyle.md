---
name: BlipAddForStyle
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForStyle

Creates a marker from a map style and returns its handle.

```lua
BlipAddForStyle(styleHash: Hash): integer
```

## Parameters

- `styleHash` (Hash): The look, by its name or its hash: [values.md](../../values.md) has the 200 of them, for example "BLIP_STYLE_GARAGE" or "BLIP_STYLE_STORE_BAR".

## Returns

A handle for the new map marker.

## Notes

Client only. Tried in the game on 24/12/2026. An unknown name is accepted without a word: check yours in [values.md](../../values.md).

## Example

```lua
-- a garage on the map
local blip = BlipAddForStyle('BLIP_STYLE_GARAGE')
if blip ~= 0 then SetBlipCoords(blip, vector3(120.0, -40.0, 7.0)) end
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
