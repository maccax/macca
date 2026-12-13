---
name: QueueSavegameOperation
kind: native
category: MISC
status: experimental
confidence: verified
---

# QueueSavegameOperation

Queues a save operation. Only operation selectors 0 and 1 pass the initial check.

```lua
QueueSavegameOperation(operation: integer): boolean
```

## Parameters

- `operation` (integer): Save operation selector, 0 or 1. The mapping to named operations is unconfirmed. Observed examples include 1, 0.

## Returns

True if the request was accepted, otherwise false.

## Notes

Client only.

See also: GetStatusOfSavegameOperation
