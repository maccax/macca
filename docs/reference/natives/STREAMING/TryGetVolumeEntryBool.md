---
name: TryGetVolumeEntryBool
kind: native
category: STREAMING
status: stable
confidence: verified
---

# TryGetVolumeEntryBool

Reads a boolean volume property and reports success.

```lua
TryGetVolumeEntryBool(volumeId: integer, entryKey: Hash): (boolean, boolean)
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.

## Returns

- `result` (boolean): True when the entry was read.
- `result` (boolean): Receives the boolean on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = TryGetVolumeEntryBool(volume, entryKey)
print(found, value)
```
