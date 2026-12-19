---
name: ClearArea
kind: native
category: MISC
status: stable
confidence: verified
---

# ClearArea

Clears selected classes of world objects within a radius.

```lua
ClearArea(center: vector3, radius: number, clearMask: int64): void
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 5, 300, 10, 20, 15, 99999, 1.0, 25, 3, 6, 1.5.
- `clearMask` (int64): 64-bit selection mask for clearing. Individual object-class bits are not fully mapped. Common examples include 190580099, 5242889, 8, 1074004024, 56446395, 17408, 19456, 0x80004400, 391384825, 40, 190580107, 1.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearArea(GetEntityCoords(PlayerPedId()), 1.0, 0)
```
