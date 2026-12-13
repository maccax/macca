---
name: IsThreadExitRequested
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# IsThreadExitRequested

Reads the exit-request flag of the current game script thread.

```lua
IsThreadExitRequested(): boolean
```

## Returns

True when the current game script has a pending exit request.

## Notes

Client only. Requires a valid current game script thread.

See also: GetHashOfThisScriptName, SetScriptWithNameHashAsNoLongerNeeded, StartNewScriptWithNameHash, SetThisThreadPriority
