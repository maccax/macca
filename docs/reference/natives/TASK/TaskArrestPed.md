---
name: TaskArrestPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskArrestPed

Tells the ped to arrest another character.

```lua
TaskArrestPed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'officer' arrests the player
local function arrestMe(officer)
    TaskArrestPed(officer, PlayerPedId())
end
```
