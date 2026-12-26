---
name: PinMapEntityByDescriptor
kind: native
category: MAP
status: experimental
confidence: probable
---

# PinMapEntityByDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a map entity pin using two blocks. An empty first block returns zero.

```lua
PinMapEntityByDescriptor(firstData: bytes[16], secondData: bytes[16], selector: integer): integer
```

## Parameters

- `firstData` (bytes[16]): Full nonzero map identifier.
- `secondData` (bytes[16]): Matching second location block.
- `selector` (integer): Search option, 5 observed.

## Returns

Requests a map entity pin using two blocks. An empty first block returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstData: full nonzero map identifier
-- secondData: matching second location block
-- selector: search option, 5 observed
print(PinMapEntityByDescriptor(firstData, secondData, selector))
```
