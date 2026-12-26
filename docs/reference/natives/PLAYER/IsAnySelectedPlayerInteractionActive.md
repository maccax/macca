---
name: IsAnySelectedPlayerInteractionActive
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsAnySelectedPlayerInteractionActive

Checks whether any of six selected interactions is registered. An empty mask returns false.

```lua
IsAnySelectedPlayerInteractionActive(actionMask: uint32): boolean
```

## Parameters

- `actionMask` (uint32): Combine 1, 2, 4, 8, 16 and 32. Action names unknown.

## Returns

True if at least one of six interactions is selected and registered, false for an empty mask.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAnySelectedPlayerInteractionActive(0))
```
