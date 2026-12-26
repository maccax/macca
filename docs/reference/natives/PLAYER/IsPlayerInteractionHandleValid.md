---
name: IsPlayerInteractionHandleValid
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerInteractionHandleValid

Checks whether an interaction handle still resolves to a live entry in either registry.

```lua
IsPlayerInteractionHandleValid(handle: integer): boolean
```

## Parameters

- `handle` (integer): Interaction handle returned for an entity.

## Returns

True if the interaction handle still identifies a live entry in either registry.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerInteractionHandleValid(0))
```
