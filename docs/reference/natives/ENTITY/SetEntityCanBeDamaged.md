---
name: SetEntityCanBeDamaged
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCanBeDamaged

Enables or disables damage to the entity.

```lua
SetEntityCanBeDamaged(entity: Entity, canBeDamaged: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `canBeDamaged` (boolean): true permits damage, false suppresses it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetEntityCanBeDamaged(PlayerPedId(), true)
```

See also: GetEntityCanBeDamaged
