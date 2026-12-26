---
name: GetEntityDamageByCause
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityDamageByCause

Returns a matching damage value within the age limit, or zero.

```lua
GetEntityDamageByCause(entity: Entity, damageKey: Hash, maxAge: integer): number
```

## Parameters

- `entity` (Entity): Entity to use.
- `damageKey` (Hash): Damage cause hash to match.
- `maxAge` (integer): Maximum age, zero removes the limit.

## Returns

The damage value matching the cause and age limit, or 0.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityDamageByCause(PlayerPedId(), damageKey, 0))
```
