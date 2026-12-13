---
name: Macca.ResultAsVector
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsVector

Requests a three-component vector result from Macca.InvokeNative.

```lua
Macca.ResultAsVector(): ResultMarker
```

## Returns

Marker matching the declared three-component vector result.

## Notes

Client only.

## Example

```lua
local p = Macca.InvokeNative("GetEntityCoords", PlayerPedId(), true, Macca.ResultAsVector())
print(p.z)
```

See also: Macca.InvokeNative
