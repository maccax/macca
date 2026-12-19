---
name: SetVolumeEntryValue
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetVolumeEntryValue

Sets a keyed value on a volume. Creates the component if needed.

```lua
SetVolumeEntryValue(volumeId: integer, entryKey: Hash, value: integer): boolean
```

## Parameters

- `volumeId` (integer): Volume to update.
- `entryKey` (Hash): Key of the entry to find or create.
- `value` (integer): Value to store in the entry.

## Returns

Boolean.

## Notes

Experimental client call.
