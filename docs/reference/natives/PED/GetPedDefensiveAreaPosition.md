---
name: GetPedDefensiveAreaPosition
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedDefensiveAreaPosition

Returns a position associated with the defensive area.

```lua
GetPedDefensiveAreaPosition(ped: Ped, areaOption: boolean = false): vector3
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

World position returned for the selected defensive area.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedDefensiveAreaPosition(PlayerPedId(), true))
```

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, IsPedDefensiveAreaActive, RemovePedDefensiveArea
