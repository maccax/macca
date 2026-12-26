---
name: QueueScriptTaskFromParameters
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# QueueScriptTaskFromParameters

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a caller-owned request and returns its 64-bit task result. The owner context and request token must match.

```lua
QueueScriptTaskFromParameters(requestType: integer, first: bytes[16], second: bytes[16], option: boolean, context: int64, taskToken: uint32): int64
```

## Parameters

- `requestType` (integer): Selects the type of request. Signed 32-bit input. Which values are valid is not known yet.
- `first` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.
- `second` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.
- `option` (boolean): Selects an option of the operation.
- `context` (int64): Context that owns the request.
- `taskToken` (uint32): Token of the owning task, observed value 30751.

## Returns

64-bit result.

## Notes

Requires the owning script task context and a valid token.
