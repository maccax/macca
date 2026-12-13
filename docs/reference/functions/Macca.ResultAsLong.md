---
name: Macca.ResultAsLong
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsLong

Requests a signed 64-bit integer result from Macca.InvokeNative.

```lua
Macca.ResultAsLong(): ResultMarker
```

## Returns

Marker matching the declared signed 64-bit integer result.

## Notes

Client only.

## Example

```lua
print(Macca.InvokeNative("GetEntityModel", PlayerPedId(), Macca.ResultAsLong()))
```

See also: Macca.InvokeNative
