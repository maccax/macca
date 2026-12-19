---
name: ShootTriggerAtCoords
kind: native
category: PED
status: stable
confidence: probable
---

# ShootTriggerAtCoords

Evaluates a shooting trigger at the supplied coordinates and returns a vector.

```lua
ShootTriggerAtCoords(ped: Ped, position: vector3, triggerOption: boolean, triggerValue: number, triggerMode: integer, triggerScale: number): vector3
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `triggerOption` (boolean): Additional trigger switch. The effect of each state is unresolved.
- `triggerValue` (number): Additional trigger value parameter. Its interpretation and accepted range remain unconfirmed.
- `triggerMode` (integer): Additional trigger mode parameter. Its interpretation and accepted range remain unconfirmed.
- `triggerScale` (number): Additional trigger scale parameter. Its interpretation and accepted range remain unconfirmed.

## Returns

Three-component result. Its physical interpretation remains unconfirmed.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ShootTriggerAtCoords(PlayerPedId(), GetEntityCoords(PlayerPedId()), true, 1.0, 0, 1.0))
```

See also: DoesEntityExist, IsEntityAPed
