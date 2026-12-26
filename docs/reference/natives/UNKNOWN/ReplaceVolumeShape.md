---
name: ReplaceVolumeShape
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# ReplaceVolumeShape

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Replaces the volume shape and requests an update. Returns true if the replacement succeeds.

```lua
ReplaceVolumeShape(volumeId: integer, shape: int64): boolean
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `shape` (int64): Managed descriptor for the new shape.

## Returns

Replaces the volume shape and requests an update. Returns true if the replacement succeeds.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- shape: managed descriptor for the new shape
print(ReplaceVolumeShape(volumeId, shape))
```
