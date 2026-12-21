---
name: GetBoatModelLengthClass
kind: native
category: PATH
status: stable
confidence: verified
---

# GetBoatModelLengthClass

Returns 1, 2 or 3 by boat length. Returns 0 for unsupported model types.

```lua
GetBoatModelLengthClass(modelId: Model): uint32
```

## Parameters

- `modelId` (Model): Full vehicle model identifier.

## Returns

Returns 1, 2 or 3 by boat length. Returns 0 for unsupported model types.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBoatModelLengthClass('akane'))
```
