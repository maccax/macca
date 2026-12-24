---
name: SetPedDefensiveAreaDirection
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDefensiveAreaDirection

Sets a direction for the ped's defensive area.

```lua
SetPedDefensiveAreaDirection(ped: Ped, direction: vector3, areaOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `direction` (vector3): Direction of the defensive area in three dimensions.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' defends the place towards the north
local function faceNorth(guard)
    SetPedDefensiveAreaDirection(guard, vector3(0.0, 1.0, 0.0))
end
```

See also: DoesEntityExist, IsEntityAPed
