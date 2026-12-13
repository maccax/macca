---
name: SetEntityHasGravity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityHasGravity

Enables or disables gravity on the entity.

```lua
SetEntityHasGravity(entity: Entity, hasGravity: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `hasGravity` (boolean): true enables gravity for the entity.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetEntityHasGravity(PlayerPedId(), true)
```

See also: IsEntityInAir, IsEntityStatic
