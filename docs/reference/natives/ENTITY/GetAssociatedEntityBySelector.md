---
name: GetAssociatedEntityBySelector
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetAssociatedEntityBySelector

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the linked entity for a selector, or an empty reference.

```lua
GetAssociatedEntityBySelector(entity: Entity, selector: integer): Entity
```

## Parameters

- `entity` (Entity): Entity to use.
- `selector` (integer): Operation selector, exact meaning not confirmed yet.

## Returns

Returns the linked entity for a selector, or an empty reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- selector: operation selector, exact meaning unconfirmed
print(GetAssociatedEntityBySelector(PlayerPedId(), selector))
```
