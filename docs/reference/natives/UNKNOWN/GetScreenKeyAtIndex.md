---
name: GetScreenKeyAtIndex
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScreenKeyAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a screen key in a definition at index 0 to 3. Returns zero if the lookup fails.

```lua
GetScreenKeyAtIndex(definitionId: int64, index: uint32): uint32
```

## Parameters

- `definitionId` (int64): Screen definition identifier.
- `index` (uint32): Zero-based index up to 3.

## Returns

Reads a screen key in a definition at index 0 to 3. Returns zero if the lookup fails.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- definitionId: screen definition identifier
-- index: zero-based index up to 3
print(GetScreenKeyAtIndex(definitionId, index))
```
