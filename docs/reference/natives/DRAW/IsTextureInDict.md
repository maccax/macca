---
name: IsTextureInDict
kind: native
category: DRAW
status: stable
confidence: strong
---

# IsTextureInDict

Tells whether a loaded dictionary has a picture of this name.

```lua
IsTextureInDict(dictionary: Hash64, texture: Hash): boolean
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).
- `texture` (Hash): Name of the picture, for example 'blip_car'.

## Returns

true when the dictionary has this picture.

## Notes

Client only. Load the dictionary first. Tried in game on 24/12/2026 on 2,057 pictures; false for an invented name.

## Example

```lua
if IsTextureInDict('blips', 'blip_car') then print('found') end
```

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded
