---
name: GetCollectableModel
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableModel

Returns the model ID associated with a collectable definition.

```lua
GetCollectableModel(recordId: integer): int64
```

## Parameters

- `recordId` (integer): Identifier of the record to resolve.

## Returns

int64 value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCollectableModel(0))
```
