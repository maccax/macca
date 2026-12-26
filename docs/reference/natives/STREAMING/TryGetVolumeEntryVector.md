---
name: TryGetVolumeEntryVector
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# TryGetVolumeEntryVector

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a vector volume property and reports success.

```lua
TryGetVolumeEntryVector(volumeId: integer, entryKey: Hash): (boolean, vector3)
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.

## Returns

- `result` (boolean): True when the entry was read.
- `result` (vector3): Receives the vector on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetVolumeEntryVector(volumeId, entryKey)
```
