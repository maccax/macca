---
name: CreateScriptObjectByTypeId
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# CreateScriptObjectByTypeId

Requests a managed object using its type ID. Failure may return a null reference.

```lua
CreateScriptObjectByTypeId(scriptType: int64): int64
```

## Parameters

- `scriptType` (int64): 64-bit managed type ID.

## Returns

A reference to the requested managed object, possibly null on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateScriptObjectByTypeId(0))
```
