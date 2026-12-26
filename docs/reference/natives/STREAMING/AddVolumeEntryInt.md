---
name: AddVolumeEntryInt
kind: native
category: STREAMING
status: stable
confidence: strong
---

# AddVolumeEntryInt

Adds a 32-bit volume property without overwriting an existing value. Signed interpretation is not confirmed yet.

```lua
AddVolumeEntryInt(volumeId: integer, entryKey: Hash, value: integer): boolean
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.
- `value` (integer): Integer value to pass.

## Returns

Adds a 32-bit volume property without overwriting an existing value. Signed interpretation is not confirmed yet.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(AddVolumeEntryInt(zone, entryKey, 0))
```
