---
name: IsModelValid
kind: function
category: STREAMING
status: stable
confidence: verified
---

# IsModelValid

Tests whether the game recognizes a model.

```lua
IsModelValid(model: Hash): boolean
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

true for a recognized model, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsModelValid("akane"))
```

See also: RequestModel, HasModelLoaded, SetModelAsNoLongerNeeded
