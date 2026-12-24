---
name: RequestStreamedTxd
kind: native
category: DRAW
status: stable
confidence: strong
---

# RequestStreamedTxd

Loads a dictionary of pictures of the game, to draw them with DrawSpriteUv.

```lua
RequestStreamedTxd(dictionary: Hash64): void
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).

## Returns

No return value.

## Notes

Client only. Tried in game on 24/12/2026 on 47 dictionaries. The icons of the map, the display and the buttons of the controller are there at once; the others take 0.2 to 1.6 seconds.

## Example

```lua
RequestStreamedTxd('blips')
while not HasStreamedTxdLoaded('blips') do Wait(0) end
-- DrawSpriteUv, every frame. When it is no longer needed:
SetStreamedTxdAsNoLongerNeeded('blips')
```

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict
