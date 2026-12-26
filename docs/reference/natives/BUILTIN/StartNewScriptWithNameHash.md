---
name: StartNewScriptWithNameHash
kind: native
category: BUILTIN
status: experimental
confidence: probable
---

# StartNewScriptWithNameHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a game script with a typed argument object and returns a thread identifier.

```lua
StartNewScriptWithNameHash(scriptHash: Hash, scriptArgs: script argument object, stackSize: uint32): uint32
```

## Parameters

- `scriptHash` (Hash): Name or hash of the game script program.
- `scriptArgs` (script argument object): Typed argument object passed to the new thread. The object describes the size and representation of its data.
- `stackSize` (uint32): Thread start setting associated with stack allocation. The unit and permitted sizes are not confirmed yet.

## Returns

New thread identifier. The failure value is not confirmed yet.

## Notes

A compatible binding for the game object or writable output is required.

See also: GetHashOfThisScriptName, SetScriptWithNameHashAsNoLongerNeeded, IsThreadExitRequested, SetThisThreadPriority
