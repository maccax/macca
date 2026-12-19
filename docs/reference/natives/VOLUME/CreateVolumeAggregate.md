---
name: CreateVolumeAggregate
kind: native
category: VOLUME
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateVolumeAggregate())
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume
