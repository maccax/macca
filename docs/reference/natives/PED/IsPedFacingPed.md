---
name: IsPedFacingPed
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedFacingPed

Checks whether the horizontal bearing to the other ped lies within the angular tolerance.

```lua
IsPedFacingPed(ped: Ped, targetPed: Ped, angle: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.
- `angle` (number): Horizontal angular tolerance in radians. π covers a half-turn. Observed values include 0.5235988, 0.7853982, 1.047198, 1.570796, 3.141593, 10.

## Returns

true if the horizontal bearing to the other ped lies within the angular tolerance, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedFacingPed(PlayerPedId(), PlayerPedId(), 1.0))
```

See also: DoesEntityExist, IsEntityAPed
