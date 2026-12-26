---
name: GetVolumeKeyById
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetVolumeKeyById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the key associated with a volume identifier, or zero if the volume cannot be found.

```lua
GetVolumeKeyById(volumeId: integer): Hash
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

Returns the key associated with a volume identifier, or zero if the volume cannot be found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
print(GetVolumeKeyById(volumeId))
```
