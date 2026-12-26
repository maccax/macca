---
name: Unnamed_14362
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14362

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Processes a 32-byte descriptor in the selected script context and returns a 64-bit value.

```lua
Unnamed_14362(contextId: integer, descriptor: bytes[32]): int64
```

## Parameters

- `contextId` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `descriptor` (bytes[32]): Data supplied by the caller. Its layout must be established.

## Returns

64-bit value. Processes a 32-byte descriptor in the selected script context and returns a 64-bit value.

## Notes

Experimental client call.

See also: SubmitScriptEvent

Nobody knows its real name yet: `Unnamed_14362` is a placeholder. An idea? Open an issue.
