---
name: GetInteriorFromNameHash
kind: native
category: INTERIOR
status: experimental
confidence: verified
---

# GetInteriorFromNameHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a loaded interior by its name hash. Returns the first match or zero.

```lua
GetInteriorFromNameHash(nameKey: int64): integer
```

## Parameters

- `nameKey` (int64): Full 64-bit interior name hash.

## Returns

Finds a loaded interior by its name hash. Returns the first match or zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetInteriorFromNameHash(nameKey)
```
