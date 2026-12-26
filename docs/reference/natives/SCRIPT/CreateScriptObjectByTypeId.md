---
name: CreateScriptObjectByTypeId
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# CreateScriptObjectByTypeId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a managed object using its type ID. Failure may return a null reference.

```lua
CreateScriptObjectByTypeId(scriptType: int64): int64
```

## Parameters

- `scriptType` (int64): 64-bit managed type ID.

## Returns

Requests a managed object using its type ID. Failure may return a null reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scriptType: 64-bit managed type ID
print(CreateScriptObjectByTypeId(scriptType))
```
