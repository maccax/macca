---
name: RemovePedDefensiveArea
kind: native
category: PED
status: experimental
confidence: probable
---

# RemovePedDefensiveArea

Removes the defensive area assigned to the ped.

```lua
RemovePedDefensiveArea(ped: Ped, areaOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive
