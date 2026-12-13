---
name: GetHashOfThisScriptName
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetHashOfThisScriptName

Reads the name hash of the game script currently executing.

```lua
GetHashOfThisScriptName(): Hash
```

## Returns

Name hash of the currently executing game program.

## Notes

Client only. Requires a valid current game script thread.

See also: SetScriptWithNameHashAsNoLongerNeeded, IsThreadExitRequested, StartNewScriptWithNameHash, SetThisThreadPriority
