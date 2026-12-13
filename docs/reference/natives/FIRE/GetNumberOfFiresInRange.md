---
name: GetNumberOfFiresInRange
kind: native
category: FIRE
status: experimental
confidence: strong
---

# GetNumberOfFiresInRange

Counts active fires within the specified distance.

```lua
GetNumberOfFiresInRange(position: vector3, radius: number): integer
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `radius` (number): Search distance from the centre in world metres. Use a nonnegative radius.

## Returns

Number of matching fires, including a fire on the radius boundary.

## Notes

Client only.

See also: StartScriptFire, GetClosestFirePos, StopFireInRange
