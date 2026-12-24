---
name: DoesStreamedTxdExist
kind: native
category: DRAW
status: stable
confidence: strong
---

# DoesStreamedTxdExist

Tells whether the game has a dictionary of pictures of this name.

```lua
DoesStreamedTxdExist(dictionary: Hash64): boolean
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).

## Returns

true when the game has this dictionary.

## Notes

Client only. Tried in game on 24/12/2026 on 47 dictionaries. false for an invented name.

## Example

```lua
print(DoesStreamedTxdExist('blips'))
```

See also: HasStreamedTxdLoaded, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict
