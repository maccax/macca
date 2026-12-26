---
name: TryGetScriptRecordPoint
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# TryGetScriptRecordPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRecordPoint(recordId, index)
```
