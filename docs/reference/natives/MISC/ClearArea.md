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

- `center` (vector3): World-space location as x, y and z in metres.
- `radius` (number): Search or effect radius in metres, measured from the center. Seen in the game: 5, 300, 10, 20, 15, 99999, 1.0, 25, 3, 6, 1.5.
- `clearMask` (int64): 64-bit selection mask for clearing. Individual object-class bits are not fully mapped. Common examples include 190580099, 5242889, 8, 1074004024, 56446395, 17408, 19456, 0x80004400, 391384825, 40, 190580107, 1.

## Returns

No return value.

## Notes

Client only. Tried in game on 26/12/2026 on the marks and the pieces left by a crash: 5242889, 56446395 and 190580107 remove them; 0, 1, 8, 40, 17408, 19456 and 1074004024 leave them there.

## Example

```lua
ClearArea(GetEntityCoords(PlayerPedId()), 10.0, 5242889)
```
