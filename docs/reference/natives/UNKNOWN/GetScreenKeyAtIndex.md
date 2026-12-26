---
name: GetScreenKeyAtIndex
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetScreenKeyAtIndex

Reads a screen key in a definition at index 0 to 3. Returns zero if the lookup fails.

```lua
GetScreenKeyAtIndex(definitionId: int64, index: uint32): uint32
```

## Parameters

- `definitionId` (int64): Screen definition identifier.
- `index` (uint32): Zero-based index up to 3.

## Returns

The screen key at the given definition index (0 to 3), or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScreenKeyAtIndex(0, 0))
```
