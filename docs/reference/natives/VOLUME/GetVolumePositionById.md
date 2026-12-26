---
name: GetVolumePositionById
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumePositionById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the position of the volume shape. A failed lookup returns the zero vector.

```lua
GetVolumePositionById(volumeId: integer): vector3
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

Returns the position of the volume shape. A failed lookup returns the zero vector.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
print(GetVolumePositionById(volumeId))
```
