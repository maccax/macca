---
name: AddVolumeEntryFromDescriptor
kind: native
category: MISC
status: experimental
confidence: strong
---

# AddVolumeEntryFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds an entry built from a compatible managed object to a volume. Returns true if the entry was added.

```lua
AddVolumeEntryFromDescriptor(volumeId: integer, descriptor: int64): boolean
```

## Parameters

- `volumeId` (integer): ID of the volume to extend.
- `descriptor` (int64): A valid managed object of the expected class. A raw number or byte buffer cannot supply this object.

## Returns

Boolean. Returns whether the entry was added.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
