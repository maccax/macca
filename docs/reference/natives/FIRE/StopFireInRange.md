---
name: StopFireInRange
kind: native
category: FIRE
status: stable
confidence: strong
---

# StopFireInRange

Requests that fires around the supplied position be extinguished.

```lua
StopFireInRange(position: vector3, radius: number): void
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `radius` (number): Search distance from the centre in world metres. Use a nonnegative radius.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopFireInRange(GetEntityCoords(PlayerPedId()), 1.0)
```

See also: StartScriptFire, GetClosestFirePos, GetNumberOfFiresInRange
