---
name: GetItemInteractionState
kind: native
category: TASK
status: stable
confidence: strong
---

# GetItemInteractionState

Returns the current item-interaction state code.

```lua
GetItemInteractionState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

The current item-interaction state code.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetItemInteractionState(PlayerPedId()))
```
