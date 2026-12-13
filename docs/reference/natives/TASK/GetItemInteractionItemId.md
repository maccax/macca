---
name: GetItemInteractionItemId
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetItemInteractionItemId

Returns the item identifier for the ped’s interaction.

```lua
GetItemInteractionItemId(ped: Ped, taskOption: boolean): uint32
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

The item identifier for the ped’s interaction.

## Notes

Client only.
