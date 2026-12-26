---
name: GetPedItemInteractionAmount
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetPedItemInteractionAmount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
GetPedItemInteractionAmount(ped, taskOption)
```
