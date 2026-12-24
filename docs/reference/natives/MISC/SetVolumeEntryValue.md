---
name: SetVolumeEntryValue
kind: native
category: MISC
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(SetVolumeEntryValue(zone, entryKey, 0))
```
