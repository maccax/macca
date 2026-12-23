---
name: RemovePedDefensiveArea
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedDefensiveArea

Removes the defensive area assigned to the ped.

```lua
RemovePedDefensiveArea(ped: Ped, areaOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedDefensiveArea(PlayerPedId(), true)
```

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive
