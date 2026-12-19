---
name: HasModelLoadedByKey
kind: native
category: STREAMING
status: stable
confidence: strong
---

# HasModelLoadedByKey

Checks whether the model associated with a key is loaded. A missing key returns false.

```lua
HasModelLoadedByKey(key: integer): boolean
```

## Parameters

- `key` (integer): Key of the record that identifies the model.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasModelLoadedByKey(0))
```

See also: HasModelLoaded
