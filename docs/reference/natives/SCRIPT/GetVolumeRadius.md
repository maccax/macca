---
name: GetVolumeRadius
kind: native
category: SCRIPT
status: experimental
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

Reads the radius associated with a volume for distance checks. Returns zero on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
print(GetVolumeRadius(volumeId))
```
