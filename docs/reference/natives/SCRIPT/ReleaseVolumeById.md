---
name: ReleaseVolumeById
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ReleaseVolumeById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases a volume by identifier. Always returns zero even if the volume is missing.

```lua
ReleaseVolumeById(volumeId: uint32): int64
```

## Parameters

- `volumeId` (uint32): Identifier of an existing volume.

## Returns

Releases a volume by identifier. Always returns zero even if the volume is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
print(ReleaseVolumeById(volumeId))
```
