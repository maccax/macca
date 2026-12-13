---
name: ClearVolumeArea
kind: native
category: MISC
status: experimental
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

No direct return value.

## Notes

Client only.
