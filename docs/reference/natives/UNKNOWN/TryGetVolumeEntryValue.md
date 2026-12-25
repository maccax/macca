---
name: TryGetVolumeEntryValue
kind: native
category: UNKNOWN
status: experimental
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

- `result` (boolean): Reads an entry of the type used by SetVolumeEntryValue. Returns false for a missing key or a type mismatch.
- `value` (uint32): 32-bit word received on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- entryKey: volume entry hash
print(TryGetVolumeEntryValue(volumeId, entryKey))
```
