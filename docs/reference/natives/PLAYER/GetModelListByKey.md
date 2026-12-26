---
name: GetModelListByKey
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetModelListByKey

Returns a managed list containing the model for this key, or an empty list for an unknown key.

```lua
GetModelListByKey(modelKey: integer): int64
```

## Parameters

- `modelKey` (integer): Key used to request the model by key.

## Returns

A managed list containing the matching model, empty for an unknown key.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetModelListByKey(0))
```
