---
name: AddBoundsToAggregateVolume
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# AddBoundsToAggregateVolume

Adds a volume's bounds to a composite volume.

```lua
AddBoundsToAggregateVolume(aggregate: integer, volume: integer): void
```

## Parameters

- `aggregate` (integer): Handle of the destination composite volume.
- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

No direct return value.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume
