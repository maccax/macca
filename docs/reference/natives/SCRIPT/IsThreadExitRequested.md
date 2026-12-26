---
name: IsThreadExitRequested
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# IsThreadExitRequested

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the exit-request flag of the current game script thread.

```lua
IsThreadExitRequested(): boolean
```

## Returns

True when the current game script has a pending exit request.

## Notes

Client only. Requires a valid current game script thread.

See also: GetHashOfThisScriptName, SetScriptWithNameHashAsNoLongerNeeded, StartNewScriptWithNameHash, SetThisThreadPriority
