---
name: CreateVolumeAggregate
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# CreateVolumeAggregate

Creates an empty aggregate volume and returns its handle.

```lua
CreateVolumeAggregate(): integer
```

## Returns

A handle for the newly created volume.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume
