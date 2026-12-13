---
name: SetScriptWithNameHashAsNoLongerNeeded
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptWithNameHashAsNoLongerNeeded

Releases one load reference to a game script by name hash. The last release allows its resources to be unloaded.

```lua
SetScriptWithNameHashAsNoLongerNeeded(scriptHash: Hash): void
```

## Parameters

- `scriptHash` (Hash): Name or hash of the game script program.

## Returns

No return value.

## Notes

Client only.

See also: GetHashOfThisScriptName, IsThreadExitRequested, StartNewScriptWithNameHash, SetThisThreadPriority
