---
name: IsEntityTouchingModel
kind: native
category: ENTITY
status: stable
confidence: verified
---

# IsEntityTouchingModel

Tests whether the entity is touching an instance of the requested model.

```lua
IsEntityTouchingModel(entity: Entity, modelId: Model): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if the entity is touching an instance of the requested model.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityTouchingModel(PlayerPedId(), 'akane'))
```
