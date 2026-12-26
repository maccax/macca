---
name: GetVolumeKeyById
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetVolumeKeyById

Returns the key associated with a volume identifier, or zero if the volume cannot be found.

```lua
GetVolumeKeyById(volumeId: integer): Hash
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

The volume's key, or 0 if the volume cannot be found.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeKeyById(0))
```
