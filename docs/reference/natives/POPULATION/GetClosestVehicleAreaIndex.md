---
name: GetClosestVehicleAreaIndex
kind: native
category: POPULATION
status: stable
confidence: verified
---

# GetClosestVehicleAreaIndex

Returns the nearest eligible vehicle area index by horizontal distance, or -1 if none qualifies.

```lua
GetClosestVehicleAreaIndex(position: vector3, radius: number, areaRestrict: boolean): integer
```

## Parameters

- `position` (vector3): World position.
- `radius` (number): Positive area radius.
- `areaRestrict` (boolean): True requires an extra property on the selected area.

## Returns

Returns the nearest eligible vehicle area index by horizontal distance, or -1 if none qualifies.

## Notes

Client only. Checked in game on 21/12/2026: a parking area 130 m away, and -1 when there is none within the radius.

## Example

```lua
print(GetClosestVehicleAreaIndex(GetEntityCoords(PlayerPedId()), 1.0, true))
```
