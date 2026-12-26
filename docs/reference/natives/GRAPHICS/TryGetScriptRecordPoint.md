---
name: TryGetScriptRecordPoint
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# TryGetScriptRecordPoint

Reads a record position. On failure, writes a zero vector and returns false.

```lua
TryGetScriptRecordPoint(recordId: uint32, index: uint32): (boolean, vector3)
```

## Parameters

- `recordId` (uint32): Script record ID.
- `index` (uint32): Zero-based point index.

## Returns

- `result` (boolean): Reads a record position. On failure, writes a zero vector and returns false.
- `pointOut` (vector3): Three output floats in a 16-byte buffer aligned to 16 bytes.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, pointOut = TryGetScriptRecordPoint(0, 0)
print(result, pointOut)
```
