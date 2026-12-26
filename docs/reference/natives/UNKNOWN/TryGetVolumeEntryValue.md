---
name: TryGetVolumeEntryValue
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# TryGetVolumeEntryValue

Reads an entry of the type used by SetVolumeEntryValue. Returns false for a missing key or a type mismatch.

```lua
TryGetVolumeEntryValue(volumeId: integer, entryKey: Hash): (boolean, uint32)
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `entryKey` (Hash): Volume entry hash.

## Returns

- `result` (boolean): True when the entry was read; false when the key is missing or holds another type.
- `value` (uint32): 32-bit word received on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, value = TryGetVolumeEntryValue(0, entryKey)
print(result, value)
```
