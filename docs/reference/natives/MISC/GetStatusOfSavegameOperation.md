---
name: GetStatusOfSavegameOperation
kind: native
category: MISC
status: experimental
confidence: verified
---

# GetStatusOfSavegameOperation

Reads the save operation status. An unsupported selector gives status 2.

```lua
GetStatusOfSavegameOperation(operation: integer): integer
```

## Parameters

- `operation` (integer): Save operation selector, 0 or 1. The mapping to named operations is unconfirmed. Observed examples include 0, 1.

## Returns

Save operation status. Code 2 is also returned for an unsupported selector.

## Notes

Client only.

See also: QueueSavegameOperation
