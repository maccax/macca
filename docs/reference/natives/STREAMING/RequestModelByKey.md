---
name: RequestModelByKey
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestModelByKey

Requests the model associated with a known key.

```lua
RequestModelByKey(key: integer): void
```

## Parameters

- `key` (integer): Key of the record that identifies the model.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestModelByKey(0)
```

See also: RequestModel
