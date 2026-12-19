---
name: IsModelValidByKey
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelValidByKey

Checks whether a key resolves to a valid model.

```lua
IsModelValidByKey(key: integer): boolean
```

## Parameters

- `key` (integer): Key of the record that identifies the model.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelValidByKey(0))
```
