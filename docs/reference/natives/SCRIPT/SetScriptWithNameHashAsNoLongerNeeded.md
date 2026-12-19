---
name: SetScriptWithNameHashAsNoLongerNeeded
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptWithNameHashAsNoLongerNeeded(scriptHash)
```

See also: GetHashOfThisScriptName, IsThreadExitRequested, StartNewScriptWithNameHash, SetThisThreadPriority
