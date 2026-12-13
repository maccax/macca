---
name: IsEntityDead
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityDead

Checks whether the entity is dead or destroyed.

```lua
IsEntityDead(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

true if the entity is dead or destroyed, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsEntityDead(PlayerPedId()))
```

See also: DeleteEntity, IsEntityAnObject, GetPedSourceOfDeath, IsPedFatallyInjured
