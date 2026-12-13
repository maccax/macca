---
name: IsEntityAPed
kind: native
category: ENTITY
status: stable
confidence: verified
---

# IsEntityAPed

Checks whether the entity is a ped.

```lua
IsEntityAPed(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

true if the entity is a ped, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsEntityAPed(PlayerPedId()))
```

See also: GetEntityType, DoesEntityExist
