---
name: GetItemInteractionItemId
kind: native
category: TASK
status: stable
confidence: strong
---

# GetItemInteractionItemId

Returns the item identifier for the ped's interaction.

```lua
GetItemInteractionItemId(ped: Ped, taskOption: boolean = false): uint32
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

The item identifier for the ped's interaction.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetItemInteractionItemId(PlayerPedId(), true))
```
