---
name: SetStreamedTxdAsNoLongerNeeded
kind: native
category: DRAW
status: stable
confidence: strong
---

# SetStreamedTxdAsNoLongerNeeded

Gives back a dictionary of pictures loaded with RequestStreamedTxd.

```lua
SetStreamedTxdAsNoLongerNeeded(dictionary: Hash64): void
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).

## Returns

No return value.

## Notes

Client only. Tried in game on 24/12/2026 on 47 dictionaries. Another resource that asked for it keeps it. Macca releases what you got from it when your resource stops.

## Example

```lua
RequestStreamedTxd('blips')
while not HasStreamedTxdLoaded('blips') do Wait(0) end
-- DrawSpriteUv, every frame. When it is no longer needed:
SetStreamedTxdAsNoLongerNeeded('blips')
```

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, RequestStreamedTxd, IsTextureInDict
