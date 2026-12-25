---
name: GetEntityDamageByCause
kind: native
category: ENTITY
status: experimental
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

Returns a matching damage value within the age limit, or zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- damageKey: damage cause hash to match
-- maxAge: maximum age, zero removes the limit
print(GetEntityDamageByCause(PlayerPedId(), damageKey, maxAge))
```
