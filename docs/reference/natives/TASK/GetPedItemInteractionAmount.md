---
name: GetPedItemInteractionAmount
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPedItemInteractionAmount

Reads the quantity of the item used in the interaction. Returns -1 without an eligible task and may return zero without an object.

```lua
GetPedItemInteractionAmount(ped: Ped, taskOption: boolean): integer
```

## Parameters

- `ped` (Ped): Current ped handle.
- `taskOption` (boolean): True looks up the interaction task directly. False requires both secondary slots.

## Returns

Reads the item amount associated with the interaction. Returns -1 without an eligible task and may return zero without an object.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedItemInteractionAmount(PlayerPedId(), true))
```
