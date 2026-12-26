---
name: RequestScriptTimerDelay
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# RequestScriptTimerDelay

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a delay on the selected thread clock. Returns a request reference. The time unit can depend on the clock.

```lua
RequestScriptTimerDelay(clock: integer, duration: uint32, context: int64, flags: integer): int64
```

## Parameters

- `clock` (integer): Thread clock selector.
- `duration` (uint32): Unsigned duration added to the current time after any conversion.
- `context` (int64): Delay request context, requires a valid reference.
- `flags` (integer): Request options, individual meanings unknown.

## Returns

64-bit result.
