---
name: TaskFollowEntityWhileAimingAtEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFollowEntityWhileAimingAtEntity

Follows one entity while aiming at another.

```lua
TaskFollowEntityWhileAimingAtEntity(ped: Ped, follow: Entity, aimAt: Entity, shoot: boolean, duration: integer, targetRadius: number, moveBlendRatio: number, flags: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `follow` (Entity): Entity to follow.
- `aimAt` (Entity): Entity to aim at.
- `shoot` (boolean): Likely allows firing while aiming. Check with a dummy.
- `duration` (integer): Positive duration or -1 for special handling. Unit not confirmed yet.
- `targetRadius` (number): Requested distance from the target.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `flags` (uint32): Movement flags. Start with zero.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' follows the player and keeps an eye on 'suspect', without shooting
local function cover(guard, suspect)
    TaskFollowEntityWhileAimingAtEntity(guard, PlayerPedId(), suspect, false, -1, 2.0, 1.0, 0)
end
```
