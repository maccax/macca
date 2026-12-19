---
name: SetScriptGroupEnabled
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptGroupEnabled

Selects the enable or disable path for a group record in the current script context.

```lua
SetScriptGroupEnabled(recordCode: uint32, enabled: boolean): void
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Experimental client call.
