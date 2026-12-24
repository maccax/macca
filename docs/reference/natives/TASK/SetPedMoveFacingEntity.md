---
name: SetPedMoveFacingEntity
kind: native
category: TASK
status: stable
confidence: verified
---

# SetPedMoveFacingEntity

Asks the moving ped to face an entity.

```lua
SetPedMoveFacingEntity(ped: Ped, target: Entity): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the ped keeps walking while turning towards the car.

## Example

```lua
-- A guard who walks while watching the player.
local function watchMe(guard)
    SetPedMoveFacingEntity(guard, PlayerPedId())
end
```
