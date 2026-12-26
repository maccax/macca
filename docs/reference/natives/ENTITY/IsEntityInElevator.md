---
name: IsEntityInElevator
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityInElevator

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the entity appears in the elevator's main occupant list.

```lua
IsEntityInElevator(elevator: Hash, entity: Entity): boolean
```

## Parameters

- `elevator` (Hash): World elevator key.
- `entity` (Entity): Live world entity.

## Returns

Checks whether the entity appears in the elevator's main occupant list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
print(IsEntityInElevator(elevator, PlayerPedId()))
```
