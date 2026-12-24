---
name: RegisterEntityInPedPerception
kind: native
category: PED
status: stable
confidence: strong
---

# RegisterEntityInPedPerception

Registers an entity in the ped's perception system.

```lua
RegisterEntityInPedPerception(ped: Ped, target: Entity): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' knows that the player is there
local function noticeMe(guard)
    RegisterEntityInPedPerception(guard, PlayerPedId())
end
```
