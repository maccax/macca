---
name: AddFleeTargetPed
kind: native
category: TASK
status: stable
confidence: strong
---

# AddFleeTargetPed

Adds a ped to avoid to the current flee task. A positive value sets the duration in seconds.

```lua
AddFleeTargetPed(ped: Ped, targetPed: Ped, durationSeconds: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `durationSeconds` (number): Duration in seconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a ped who is running away also avoids the player, for ten seconds
local function avoidMe(ped)
    AddFleeTargetPed(ped, PlayerPedId(), 10.0)
end
```
