---
name: RemoveNavmeshBlockingVolume
kind: native
category: PATH
status: experimental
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

No direct return value.

## Notes

Client only.
