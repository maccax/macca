---
name: IsThreadActive
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# IsThreadActive

Checks whether the specified game script thread is active.

```lua
IsThreadActive(threadId: integer, includeExiting: boolean = false): boolean
```

## Parameters

- `threadId` (integer): ID of a game script thread returned by the thread iterator.
- `includeExiting` (boolean): true includes threads that are exiting. Default is false.

## Returns

true if the specified game script thread is active, otherwise false.

## Notes

Client only. Enabling includeExiting includes threads in their exit states. An unknown or free thread returns false.

## Example

```lua
print(IsThreadActive(GetIdOfThisThread()))
```

See also: DoesScriptWithNameHashExist, ScriptThreadIteratorReset
