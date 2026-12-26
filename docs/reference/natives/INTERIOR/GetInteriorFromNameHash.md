---
name: GetInteriorFromNameHash
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# GetInteriorFromNameHash

Finds a loaded interior by its name hash. Returns the first match or zero.

```lua
GetInteriorFromNameHash(nameKey: int64): integer
```

## Parameters

- `nameKey` (int64): Full 64-bit interior name hash.

## Returns

The first loaded interior matching the name hash, or 0.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInteriorFromNameHash(0))
```
