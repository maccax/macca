---
name: IsEntityAttachedToAnyPed
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAttachedToAnyPed

Tests whether the attachment parent is a ped.

```lua
IsEntityAttachedToAnyPed(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the attachment parent is a ped.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityAttachedToAnyPed(PlayerPedId()))
```
