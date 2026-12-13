---
name: GetEntityCanBeDamaged
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityCanBeDamaged

Checks whether the entity can take damage.

```lua
GetEntityCanBeDamaged(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

true if the entity can take damage, otherwise false.

## Notes

Client only.

## Example

```lua
print(GetEntityCanBeDamaged(PlayerPedId()))
```

See also: SetEntityCanBeDamaged
