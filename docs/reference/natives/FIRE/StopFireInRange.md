---
name: StopFireInRange
kind: native
category: FIRE
status: stable
confidence: strong
---

# StopFireInRange

Puts out the fires around a point. A burning ped there dies.

```lua
StopFireInRange(position: vector3, radius: number): void
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `radius` (number): Search distance from the centre in world metres. Use a nonnegative radius.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: a ped on fire inside the circle dies at once, even fire-proof or invincible, as with StopEntityFire.

## Example

```lua
-- client: put out what burns within five metres of me
StopFireInRange(GetEntityCoords(PlayerPedId()), 5.0)
```

See also: StartScriptFire, GetClosestFirePos, GetNumberOfFiresInRange
