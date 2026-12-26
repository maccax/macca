---
name: QueueSavegameOperation
kind: native
category: MISC
status: experimental
confidence: verified
---

# QueueSavegameOperation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a save operation. Only operation selectors 0 and 1 pass the initial check.

```lua
QueueSavegameOperation(operation: integer): boolean
```

## Parameters

- `operation` (integer): Save operation selector, 0 or 1. The mapping to named operations is not confirmed yet. Seen in the game: 1, 0.

## Returns

True if the request was accepted, otherwise false.

## Notes

Client only.

See also: GetStatusOfSavegameOperation
