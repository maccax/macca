---
name: IsPedRunningTaskItemInteraction
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedRunningTaskItemInteraction

Checks whether the ped is performing an item interaction.

```lua
IsPedRunningTaskItemInteraction(ped: Ped, taskOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

true if the ped is performing an item interaction, otherwise false.

## Notes

Client only.

See also: GetScriptTaskStatus
