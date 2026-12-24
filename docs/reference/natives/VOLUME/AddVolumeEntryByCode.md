---
name: AddVolumeEntryByCode
kind: native
category: VOLUME
status: stable
confidence: strong
---

# AddVolumeEntryByCode

Adds a key to a volume if missing. The component holding the collection is created if needed.

```lua
AddVolumeEntryByCode(volumeId: integer, entryHash: Hash): void
```

## Parameters

- `volumeId` (integer): Volume to update.
- `entryHash` (Hash): Nonzero key to register once.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
AddVolumeEntryByCode(zone, entryHash)
```
