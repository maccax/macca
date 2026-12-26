---
name: TryGetVolumeEntryVector
kind: native
category: STREAMING
status: stable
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

- `result` (boolean): True when the entry was read.
- `result` (vector3): Receives the vector on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = TryGetVolumeEntryVector(volume, entryKey)
print(found, value)
```
