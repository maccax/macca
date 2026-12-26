---
name: HasEntityBeenDamagedByEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# HasEntityBeenDamagedByEntity

Tests whether the damage history attributes damage to the specified source.

```lua
HasEntityBeenDamagedByEntity(entity: Entity, damager: Entity, includeVehicle: boolean = true, damageOption: boolean = true): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `damager` (Entity): Handle of the candidate damage source.
- `includeVehicle` (boolean): Includes an additional damage-source check for a ped and its vehicle. Exact attribution depends on the source. Seen in the game: 1.
- `damageOption` (boolean): Second attribution switch. Its independent effect is not confirmed yet. Seen in the game: 1.

## Returns

True if the damage history attributes damage to the specified source.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- did the player hurt this character?
local function hurtByMe(ped)
    return HasEntityBeenDamagedByEntity(ped, PlayerPedId())
end
```
