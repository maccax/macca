---
name: HasEntityDirectlyDamagedEntity
kind: native
category: PED
status: stable
confidence: strong
---

# HasEntityDirectlyDamagedEntity

Checks whether the first entity is recorded as a direct source of damage to the second.

```lua
HasEntityDirectlyDamagedEntity(source: Entity, victim: Entity): boolean
```

## Parameters

- `source` (Entity): Entity to look up as the damage source.
- `victim` (Entity): Entity whose damage history is checked.

## Returns

Checks whether the first entity is recorded as a direct source of damage to the second.

## Notes

Client only. Checked in game on 21/12/2026: true for the one that did the damage, false the other way round.

## Example

```lua
-- was the player hurt by this character?
local function hurtMe(ped)
    return HasEntityDirectlyDamagedEntity(ped, PlayerPedId())
end
```
