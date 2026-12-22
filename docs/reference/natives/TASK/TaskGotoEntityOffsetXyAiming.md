---
name: TaskGotoEntityOffsetXyAiming
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGotoEntityOffsetXyAiming

Moves to a horizontal offset while aiming at the target.

```lua
TaskGotoEntityOffsetXyAiming(ped: Ped, target: Entity, shoot: boolean, duration: integer, targetRadius: number, offsetX: number, offsetY: number, moveBlendRatio: number, flags: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.
- `shoot` (boolean): Likely allows firing while aiming. Check with a dummy.
- `duration` (integer): Positive duration or -1 for special handling. Unit unconfirmed.
- `targetRadius` (number): Requested distance from the target.
- `offsetX` (number): Local X offset.
- `offsetY` (number): Local Y offset.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `flags` (uint32): Movement flags. Start with zero.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskGotoEntityOffsetXyAiming(PlayerPedId(), PlayerPedId(), true, 0, 1.0, 1.0, 1.0, 1.0, 0)
```
