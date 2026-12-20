---
name: SetModelAsNoLongerNeeded
kind: function
category: STREAMING
status: stable
confidence: verified
---

# SetModelAsNoLongerNeeded

Gives back a model your resource had asked for with RequestModel. The game unloads it when it needs the room.

```lua
SetModelAsNoLongerNeeded(model: Hash): void
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

No return value.

## Notes

Client only. It stays loaded while another resource holds it or while an entity uses it.

## Example

```lua
SetModelAsNoLongerNeeded("akane")
```

See also: RequestModel, HasModelLoaded, IsModelValid
