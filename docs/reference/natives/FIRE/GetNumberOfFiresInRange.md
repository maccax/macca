---
name: GetNumberOfFiresInRange
kind: native
category: FIRE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumberOfFiresInRange(GetEntityCoords(PlayerPedId()), 1.0))
```

See also: StartScriptFire, GetClosestFirePos, StopFireInRange
