---
name: ClearEntityScreenBindings
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ClearEntityScreenBindings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of display bindings from the entity's screens.

```lua
ClearEntityScreenBindings(entity: Entity): void
```

## Parameters

- `entity` (Entity): Live world entity.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearEntityScreenBindings(PlayerPedId())
```
