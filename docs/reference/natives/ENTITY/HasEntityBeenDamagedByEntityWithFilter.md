---
name: HasEntityBeenDamagedByEntityWithFilter
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityBeenDamagedByEntityWithFilter

Checks damage attributed to the given source by cause and age.

```lua
HasEntityBeenDamagedByEntityWithFilter(entity: Entity, damager: Entity, causeCode: integer, maxAge: uint32, includeVehicle: boolean, includeRelated: boolean): boolean
```

## Parameters

- `entity` (Entity): Entity that took the damage.
- `damager` (Entity): Damage source to look up.
- `causeCode` (integer): Comparison code derived from the damage cause.
- `maxAge` (uint32): Inclusive age limit, zero skips the limit for the direct source. Unit unconfirmed.
- `includeVehicle` (boolean): Also check the vehicle driven by the source.
- `includeRelated` (boolean): Also check another linked entity when eligible.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityBeenDamagedByEntityWithFilter(PlayerPedId(), PlayerPedId(), 0, 0, true, true))
```
