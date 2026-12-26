---
name: GetVolumeRadius
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetVolumeRadius

Reads the radius associated with a volume for distance checks. Returns zero on failure.

```lua
GetVolumeRadius(volumeId: uint32): number
```

## Parameters

- `volumeId` (uint32): Identifier of an existing volume.

## Returns

The volume's radius for distance checks, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeRadius(0))
```
