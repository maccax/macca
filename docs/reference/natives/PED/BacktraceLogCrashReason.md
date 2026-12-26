---
name: BacktraceLogCrashReason
kind: native
category: PED
status: experimental
confidence: strong
---

# BacktraceLogCrashReason

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Logs a reason prefixed with CrashNow. No direct termination was identified.

```lua
BacktraceLogCrashReason(diagnosticText: int64): void
```

## Parameters

- `diagnosticText` (int64): Reference to a valid short managed string with no private data.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
BacktraceLogCrashReason(diagnosticText)
```
