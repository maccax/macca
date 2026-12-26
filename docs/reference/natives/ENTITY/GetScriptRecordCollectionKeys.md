---
name: GetScriptRecordCollectionKeys
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetScriptRecordCollectionKeys

Returns a managed list of registered collection keys. The order is not guaranteed.

```lua
GetScriptRecordCollectionKeys(): int64
```

## Returns

A managed list of registered collection keys in unspecified order.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordCollectionKeys())
```
