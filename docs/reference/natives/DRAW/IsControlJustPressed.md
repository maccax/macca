---
name: IsControlJustPressed
kind: native
category: DRAW
status: experimental
confidence: strong
---

# IsControlJustPressed

Checks for the up-to-down transition of an input action on the current frame.

```lua
IsControlJustPressed(controlGroup: integer, actionHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries. Observed values 0, 2.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind. Observed values 0x1C698089, 0x4403F97F, 0x65F9EC5B, 0x911CB09E, 0xA8F6DE66, 0xAD7FCC5B, 0xD04E9FE2.

## Returns

True on the frame the input becomes pressed.

## Notes

Client only.

See also: IsControlPressed, DisableControlAction, DisableAllControlActions
