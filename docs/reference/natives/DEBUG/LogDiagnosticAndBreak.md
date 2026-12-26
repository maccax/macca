---
name: LogDiagnosticAndBreak
kind: native
category: DEBUG
status: experimental
confidence: verified
---

# LogDiagnosticAndBreak

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Logs a diagnostic code and immediately triggers a breakpoint. Invoking it can terminate the game session.

```lua
LogDiagnosticAndBreak(reasonCode: integer): void
```

## Parameters

- `reasonCode` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

No return value.

## Notes

Diagnostic breakpoint. Keep this probe disabled. Known name: CrashNow.
