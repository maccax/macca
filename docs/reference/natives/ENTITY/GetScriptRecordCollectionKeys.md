---
name: GetScriptRecordCollectionKeys
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetScriptRecordCollectionKeys

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a managed list of registered collection keys. The order is not guaranteed.

```lua
GetScriptRecordCollectionKeys(): int64
```

## Returns

Returns a managed list of registered collection keys. The order is not guaranteed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScriptRecordCollectionKeys()
```
