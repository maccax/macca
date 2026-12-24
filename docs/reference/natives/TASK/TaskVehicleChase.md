---
name: TaskVehicleChase
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleChase

Tells a driver to pursue an entity.

```lua
TaskVehicleChase(ped: Ped, targetEntity: Entity, chaseFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `chaseFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 2600, 6929, 334715.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' chases the player
local function chaseMe(driver)
    TaskVehicleChase(driver, PlayerPedId(), 2600)
end
```
