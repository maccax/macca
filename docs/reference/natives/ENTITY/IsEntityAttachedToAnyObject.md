---
name: IsEntityAttachedToAnyObject
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAttachedToAnyObject

Tests whether the attachment parent is an object.

```lua
IsEntityAttachedToAnyObject(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the attachment parent is an object.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityAttachedToAnyObject(PlayerPedId()))
```
