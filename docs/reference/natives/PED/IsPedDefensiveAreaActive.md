---
name: IsPedDefensiveAreaActive
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedDefensiveAreaActive

Checks whether a defensive area is active for the ped.

```lua
IsPedDefensiveAreaActive(ped: Ped, areaOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

true if a defensive area is active for the ped, otherwise false.

## Notes

Experimental.

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, RemovePedDefensiveArea
