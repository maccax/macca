---
name: IsEntityVisibleToScript
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityVisibleToScript

Tests whether the entity is visible to the script.

```lua
IsEntityVisibleToScript(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is visible to the script.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityVisibleToScript(PlayerPedId()))
```
