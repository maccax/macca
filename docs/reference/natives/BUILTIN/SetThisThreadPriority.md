---
name: SetThisThreadPriority
kind: native
category: BUILTIN
status: experimental
confidence: strong
---

# SetThisThreadPriority

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the scheduling priority of the current game script thread.

```lua
SetThisThreadPriority(priority: integer): void
```

## Parameters

- `priority` (integer): Priority value stored on the current thread. Numerical scheduling tiers are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Requires a valid current game script thread.

See also: GetHashOfThisScriptName, SetScriptWithNameHashAsNoLongerNeeded, IsThreadExitRequested, StartNewScriptWithNameHash
