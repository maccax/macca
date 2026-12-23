---
name: IsPedDefensiveAreaActive
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedDefensiveAreaActive

Checks whether a defensive area is active for the ped.

```lua
IsPedDefensiveAreaActive(ped: Ped, areaOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

true if a defensive area is active for the ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedDefensiveAreaActive(PlayerPedId(), true))
```

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, RemovePedDefensiveArea
