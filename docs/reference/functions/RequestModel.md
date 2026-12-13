---
name: RequestModel
kind: function
category: STREAMING
status: stable
confidence: verified
---

# RequestModel

Asks the game to stream a model. Loading continues on subsequent frames.

```lua
RequestModel(model: Hash): void
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
RequestModel("akane")
print(HasModelLoaded("akane"))
```

See also: HasModelLoaded, SetModelAsNoLongerNeeded, IsModelValid
