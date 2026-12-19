---
name: SetHdArea
kind: native
category: STREAMING
status: stable
confidence: strong
---

# SetHdArea

Specifies a region to receive high-detail streaming.

```lua
SetHdArea(center: vector3, radius: number): void
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 0.5.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetHdArea(GetEntityCoords(PlayerPedId()), 1.0)
```
