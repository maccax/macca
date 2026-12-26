---
name: TaskCombatPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCombatPed

Assigns the ped a combat task against another ped.

```lua
TaskCombatPed(ped: Ped, targetPed: Ped, combatFlags: uint32 = 0, secondaryFlags: uint32 = 0): void
```

## Parameters

- `ped` (Ped): Ped assigned to combat. Zero can add the task to an open sequence.
- `targetPed` (Ped): The target must be an existing ped.
- `combatFlags` (uint32, 0 by default): A mask: the task keeps bits 0 to 27 and ignores the others. What each bit does is still unknown: leave 0, the base setting.
- `secondaryFlags` (uint32, 0 by default): A mask that guides the choice of the combat mode. Partly understood: 1 suggests a fallback mode; 2 forces another one, which comes first; 4 blocks 32; 16 rules out two choices; 32 allows one more; 128 removes a check between the character and its target; 1024 removes a second search. What they look like is not checked in game: leave 0, the base setting.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local function startCombat(ped, targetPed)
    TaskCombatPed(ped, targetPed)
end
```

See also: SetPedKeepTask, IsPedInCombat
