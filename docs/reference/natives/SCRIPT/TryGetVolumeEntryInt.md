---
name: TryGetVolumeEntryInt
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetVolumeEntryInt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the 32 bits of an integer volume entry. Returns false if the key is absent or the type differs.

```lua
TryGetVolumeEntryInt(volumeId: integer, entryKey: Hash): (boolean, uint32)
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `entryKey` (Hash): Volume entry hash.

## Returns

- `result` (boolean): Reads the 32 bits of an integer volume entry. Returns false if the key is absent or the type differs.
- `value` (uint32): Output word to interpret according to the sign of the original value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- entryKey: volume entry hash
print(TryGetVolumeEntryInt(volumeId, entryKey))
```
