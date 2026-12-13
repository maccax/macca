---
name: DoesScriptWithNameHashExist
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# DoesScriptWithNameHashExist

Checks whether the game has a script program registered under this name or hash.

```lua
DoesScriptWithNameHashExist(scriptHash: Hash): boolean
```

## Parameters

- `scriptHash` (Hash): Registered game script program name or hash.

## Returns

true if the game has a script program registered under this name or hash, otherwise false.

## Notes

Client only.

## Example

```lua
local id = GetIdOfThisThread()
if id ~= 0 then print(DoesScriptWithNameHashExist(GetHashOfThread(id))) end
```

See also: RequestThreadExit, IsThreadActive
