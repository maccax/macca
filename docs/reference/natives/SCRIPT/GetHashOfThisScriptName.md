---
name: GetHashOfThisScriptName
kind: native
category: SCRIPT
status: stable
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

Client only. Requires a valid current game script thread. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetHashOfThisScriptName())
```

See also: SetScriptWithNameHashAsNoLongerNeeded, IsThreadExitRequested, StartNewScriptWithNameHash, SetThisThreadPriority
