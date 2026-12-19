---
name: ShootTriggerAtCoords
kind: native
category: PED
status: stable
confidence: probable
---

# ShootTriggerAtCoords

Requests a shot toward the specified point and returns the associated object reference when available, or zero.

```lua
ShootTriggerAtCoords(ped: Ped, position: vector3, triggerOption: boolean, triggerValue: number, triggerMode: integer, triggerScale: number): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `triggerOption` (boolean): Additional trigger switch. The effect of each state is unresolved.
- `triggerValue` (number): Additional trigger value parameter. Its interpretation and accepted range remain unconfirmed.
- `triggerMode` (integer): Additional trigger mode parameter. Its interpretation and accepted range remain unconfirmed.
- `triggerScale` (number): Additional trigger scale parameter. Its interpretation and accepted range remain unconfirmed.

## Returns

The entity, or 0.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ShootTriggerAtCoords(ped, position, triggerOption, triggerValue, triggerMode, triggerScale)
```

See also: DoesEntityExist, IsEntityAPed
