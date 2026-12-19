---
name: RemoveVolumeEntryByCode
kind: native
category: VOLUME
status: experimental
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

Experimental client call.
