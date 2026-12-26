---
name: TryGetVolumeLocationDataByIndex
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetVolumeLocationDataByIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a volume location by index. Writes its position, orientation and associated data. Returns false for a missing entry.

```lua
TryGetVolumeLocationDataByIndex(index: uint32, location: bytes[40]): (boolean, bytes[40])
```

## Parameters

- `index` (uint32): Zero-based index in the current list.
- `location` (bytes[40]): Buffer with an eight-byte header kept intact followed by 32 data bytes.

## Returns

- `result` (boolean): Reads a volume location by index. Writes its position, orientation and associated data. Returns false for a missing entry.
- `location` (bytes[40]): Buffer with an eight-byte header kept intact followed by 32 data bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- index: zero-based index in the current list
-- location: buffer with an eight-byte header kept intact followed by 32 data bytes
print(TryGetVolumeLocationDataByIndex(index, location))
```
