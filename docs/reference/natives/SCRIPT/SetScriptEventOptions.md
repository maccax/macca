---
name: SetScriptEventOptions
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptEventOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Passes event options by key in the current context.

```lua
SetScriptEventOptions(key: integer, payload: bytes[8]): void
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `payload` (bytes[8]): Eight-byte slot whose first six bytes carry the options.

## Returns

No return value.
