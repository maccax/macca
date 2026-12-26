---
name: GetModelListByKey
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetModelListByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a managed list containing the model for this key, or an empty list for an unknown key.

```lua
GetModelListByKey(modelKey: integer): int64
```

## Parameters

- `modelKey` (integer): Key used to request the model by key.

## Returns

Returns a managed list containing the model for this key, or an empty list for an unknown key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetModelListByKey(modelKey)
```
