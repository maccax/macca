---
name: RemoveVolumeExtension
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# RemoveVolumeExtension

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the volume extension and reports whether it was found.

```lua
RemoveVolumeExtension(volumeId: integer): boolean
```

## Parameters

- `volumeId` (integer): Valid volume ID.

## Returns

Removes the volume extension and reports whether it was found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: valid volume ID
print(RemoveVolumeExtension(volumeId))
```
