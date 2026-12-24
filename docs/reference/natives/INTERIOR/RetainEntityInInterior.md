---
name: RetainEntityInInterior
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# RetainEntityInInterior

Associates the entity with the specified interior for retention.

```lua
RetainEntityInInterior(entity: Entity, interior: integer): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
RetainEntityInInterior(PlayerPedId(), interior)
```
