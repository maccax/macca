---
name: DoesEntityExist
kind: native
category: ENTITY
status: stable
confidence: verified
---

# DoesEntityExist

Checks whether the reference still identifies an entity in the world.

```lua
DoesEntityExist(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

true if the reference still identifies an entity in the world, otherwise false.

## Notes

Client only.

## Example

```lua
print(DoesEntityExist(PlayerPedId()))
```

See also: IsEntityAPed, DeleteEntity
