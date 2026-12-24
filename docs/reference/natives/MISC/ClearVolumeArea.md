---
name: ClearVolumeArea
kind: native
category: MISC
status: stable
confidence: strong
---

# ClearVolumeArea

Clears the selected classes of objects inside a volume.

```lua
ClearVolumeArea(volume: integer, clearMask: int64): void
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `clearMask` (int64): 64-bit selection mask for clearing. Individual object-class bits are not fully mapped. Observed examples include 190580107, 459015555, 56, 190579083, 0x81040008, 190580099, 1074004024, 0x81040000, 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
ClearVolumeArea(zone, 0)
```
