---
name: GetIsCarriableEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# GetIsCarriableEntity

Checks whether an entity is classified as carriable.

```lua
GetIsCarriableEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity affected by the operation.

## Returns

true if an entity is classified as carriable, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIsCarriableEntity(PlayerPedId()))
```
