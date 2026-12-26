---
name: IsPlayerInteractionHandleValid
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerInteractionHandleValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an interaction handle still resolves to a live entry in either registry.

```lua
IsPlayerInteractionHandleValid(handle: integer): boolean
```

## Parameters

- `handle` (integer): Interaction handle returned for an entity.

## Returns

Checks whether an interaction handle still resolves to a live entry in either registry.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- handle: interaction handle returned for an entity
print(IsPlayerInteractionHandleValid(handle))
```
