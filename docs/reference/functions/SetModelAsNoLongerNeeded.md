---
name: SetModelAsNoLongerNeeded
kind: function
category: STREAMING
status: stable
confidence: verified
---

# SetModelAsNoLongerNeeded

Accepts a release notification. The game manages unused models automatically.

```lua
SetModelAsNoLongerNeeded(model: Hash): void
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

No return value.

## Notes

Client only. This compatibility call has no immediate effect on loading state.

## Example

```lua
SetModelAsNoLongerNeeded("akane")
```

See also: RequestModel, HasModelLoaded, IsModelValid
