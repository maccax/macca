---
name: RequestPlayerActionRelease
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RequestPlayerActionRelease

Requests release of a player action through a callback. The exact time at which the ID becomes invalid is unconfirmed.

```lua
RequestPlayerActionRelease(actionId: integer): void
```

## Parameters

- `actionId` (integer): ID of the action being released.

## Returns

No return value.

## Notes

Experimental client call.
