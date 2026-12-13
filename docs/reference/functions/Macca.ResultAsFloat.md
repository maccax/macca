---
name: Macca.ResultAsFloat
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsFloat

Requests a single-precision number result from Macca.InvokeNative.

```lua
Macca.ResultAsFloat(): ResultMarker
```

## Returns

Marker matching the declared single-precision number result.

## Notes

Client only.

## Example

```lua
print(Macca.InvokeNative("GetEntityHeading", PlayerPedId(), Macca.ResultAsFloat()))
```

See also: Macca.InvokeNative
