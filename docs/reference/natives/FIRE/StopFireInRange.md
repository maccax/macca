---
name: StopFireInRange
kind: native
category: FIRE
status: experimental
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

Client only.

See also: StartScriptFire, GetClosestFirePos, GetNumberOfFiresInRange
