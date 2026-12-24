---
name: RemoveNavmeshBlockingVolume
kind: native
category: PATH
status: stable
confidence: strong
---

# RemoveNavmeshBlockingVolume

Removes the navigation obstruction registered for the volume.

```lua
RemoveNavmeshBlockingVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
RemoveNavmeshBlockingVolume(zone)
```
