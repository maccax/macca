---
name: Macca.ResultAsEntity
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsEntity

Requests an entity handle result from Macca.InvokeNative.

```lua
Macca.ResultAsEntity(): ResultMarker
```

## Returns

Marker matching the declared entity handle result.

## Notes

Client only.

## Example

```lua
local ped = Macca.InvokeNative("PlayerPedId", Macca.ResultAsEntity())
print(ped)
```

See also: Macca.InvokeNative
