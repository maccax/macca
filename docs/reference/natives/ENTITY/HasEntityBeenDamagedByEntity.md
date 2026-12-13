---
name: HasEntityBeenDamagedByEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# HasEntityBeenDamagedByEntity

Tests whether the damage history attributes damage to the specified source.

```lua
HasEntityBeenDamagedByEntity(entity: Entity, damager: Entity, includeVehicle: boolean, damageOption: boolean): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `damager` (Entity): Handle of the candidate damage source.
- `includeVehicle` (boolean): Includes an additional damage-source check for a ped and its vehicle. Exact attribution depends on the source. Observed values (1).
- `damageOption` (boolean): Second attribution switch. Its independent effect is unconfirmed. Observed values (1).

## Returns

True if the damage history attributes damage to the specified source.

## Notes

Experimental client call.
