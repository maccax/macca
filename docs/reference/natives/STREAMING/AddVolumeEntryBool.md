---
name: AddVolumeEntryBool
kind: native
category: STREAMING
status: stable
confidence: verified
---

# AddVolumeEntryBool

Adds a boolean property to the volume. Refuses to overwrite an existing property.

```lua
AddVolumeEntryBool(volumeId: integer, entryKey: Hash, enabled: boolean): boolean
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.
- `enabled` (boolean): True to enable, false to disable.

## Returns

True if the boolean property was added to the volume without replacing an existing property.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(AddVolumeEntryBool(zone, entryKey, true))
```
