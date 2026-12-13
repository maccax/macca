---
name: IsPedInPoint
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedInPoint

Searches for another living ped around a point and tests its relationship to the supplied ped. The exact relationship remains unconfirmed.

```lua
IsPedInPoint(ped: Ped, position: vector3, radius: number, areaOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units. Observed values include 4.
- `areaOption` (boolean): Switch forwarded to the relationship check between each candidate and the reference ped. The category selected by true is unresolved. Observed values include false.

## Returns

true if a living candidate near the point passes the relationship test against the supplied ped.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
