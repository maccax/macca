---
name: SetTaskVehicleChaseBehaviorFlag
kind: native
category: TASK
status: stable
confidence: strong
---

# SetTaskVehicleChaseBehaviorFlag

Sets or clears the selected bits on the current vehicle chase. Only the low 20 bits are used.

```lua
SetTaskVehicleChaseBehaviorFlag(ped: Ped, flags: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `flags` (uint32): What it must not do: add the numbers of [numbers.md](../../numbers.md) together, for example 1 (does not block the way).
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- 1: this driver follows, but does not block the way
local function follow(driver)
    SetTaskVehicleChaseBehaviorFlag(driver, 1, true)
end
```
