---
name: ClearEntityScreenBindings
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ClearEntityScreenBindings

Requests removal of display bindings from the entity's screens.

```lua
ClearEntityScreenBindings(entity: Entity): void
```

## Parameters

- `entity` (Entity): Live world entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearEntityScreenBindings(PlayerPedId())
```
