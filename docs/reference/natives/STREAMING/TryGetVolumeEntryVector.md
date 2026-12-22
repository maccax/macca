---
name: TryGetVolumeEntryVector
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# TryGetVolumeEntryVector

Reads a vector volume property and reports success.

```lua
TryGetVolumeEntryVector(volumeId: integer, entryKey: Hash): (boolean, vector3)
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.

## Returns

- `result` (boolean): Receives the vector on success.
- `result` (vector3): Receives the vector on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetVolumeEntryVector(volumeId, entryKey)
```
