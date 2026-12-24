---
name: HasStreamedTxdLoaded
kind: native
category: DRAW
status: stable
confidence: strong
---

# HasStreamedTxdLoaded

Tells whether a dictionary of pictures is loaded.

```lua
HasStreamedTxdLoaded(dictionary: Hash64): boolean
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).

## Returns

true once its pictures can be drawn.

## Notes

Client only. Tried in game on 24/12/2026 on 47 dictionaries.

## Example

```lua
RequestStreamedTxd('blips')
while not HasStreamedTxdLoaded('blips') do Wait(0) end
-- DrawSpriteUv, every frame. When it is no longer needed:
SetStreamedTxdAsNoLongerNeeded('blips')
```

See also: DoesStreamedTxdExist, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict
