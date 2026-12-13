---
name: IsControlPressed
kind: native
category: DRAW
status: experimental
confidence: strong
---

# IsControlPressed

Checks whether an input action is held in a control group.

```lua
IsControlPressed(controlGroup: integer, actionHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries. Observed values 0, 2.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind. Observed values include 0xB7BF12D, 0x308588E6, 0x4403F97F, 0x53296B75, 0x5B9FD4E2, 0x65D24C98, 0x6E1F639B, 0x771D6E13, 0x78114AB3, 0x8A81C00C, 0x8CC9CD42, 0x8CFFE0A1.

## Returns

True if an input action is held in a control group.

## Notes

Client only.

See also: IsControlJustPressed, DisableControlAction, DisableAllControlActions
