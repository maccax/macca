---
name: Macca.ReturnResultAnyway
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ReturnResultAnyway

Requests a signed 64-bit integer result from Macca.InvokeNative.

```lua
Macca.ReturnResultAnyway(): ResultMarker
```

## Returns

Marker matching the declared signed 64-bit integer result.

## Notes

Client only. This marker matches int64 only.

## Example

```lua
print(Macca.InvokeNative("GetEntityModel", PlayerPedId(), Macca.ReturnResultAnyway()))
```

See also: Macca.InvokeNative
