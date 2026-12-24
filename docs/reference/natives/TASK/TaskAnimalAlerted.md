---
name: TaskAnimalAlerted
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskAnimalAlerted

Assigns an alerted behaviour to an animal ped.

```lua
TaskAnimalAlerted(ped: Ped, targetEntity: Entity, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'animal' watches the player for ten seconds
local function alert(animal)
    TaskAnimalAlerted(animal, PlayerPedId(), 10000)
end
```
