---
name: RemoveVolumeEntryByCode
kind: native
category: VOLUME
status: stable
confidence: strong
---

# RemoveVolumeEntryByCode

Removes one key from a volume. The component may be discarded when all its collections are empty.

```lua
RemoveVolumeEntryByCode(volumeId: uint32, entryHash: Hash): void
```

## Parameters

- `volumeId` (uint32): Volume to update.
- `entryHash` (Hash): Registered key to remove.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
RemoveVolumeEntryByCode(zone, entryHash)
```
