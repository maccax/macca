---
name: AddVolumeEntryByCode
kind: native
category: VOLUME
status: experimental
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

Experimental client call.
