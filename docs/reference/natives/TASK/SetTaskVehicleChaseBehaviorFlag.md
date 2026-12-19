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
- `flags` (uint32): The flags, added together (bits 0 to 19).
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTaskVehicleChaseBehaviorFlag(ped, flags, enabled)
```
