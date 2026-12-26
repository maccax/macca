---
name: ClearAreaInVolumeById
kind: native
category: MISC
status: experimental
confidence: probable
---

# ClearAreaInVolumeById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests cleanup within a volume shape according to the specified mask.

```lua
ClearAreaInVolumeById(volumeId: integer, clearMask: int64): void
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `clearMask` (int64): 64-bit mask selecting the categories to process.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- clearMask: 64-bit mask selecting the categories to process
ClearAreaInVolumeById(volumeId, clearMask)
```
