---
name: StartNewScriptWithManagedArgument
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# StartNewScriptWithManagedArgument

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a script start with an optional reference and returns a 32-bit identifier.

```lua
StartNewScriptWithManagedArgument(scriptRef: int64, argument: int64): uint32
```

## Parameters

- `scriptRef` (int64): Managed reference for the script to start.
- `argument` (int64): Optional managed reference passed at startup.

## Returns

Unsigned 32-bit result.
