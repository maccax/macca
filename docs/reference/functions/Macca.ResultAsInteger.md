---
name: Macca.ResultAsInteger
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsInteger

Requests a signed 32-bit integer result from Macca.InvokeNative.

```lua
Macca.ResultAsInteger(): ResultMarker
```

## Returns

Marker matching the declared signed 32-bit integer result.

## Notes

Client only.

## Example

```lua
print(Macca.InvokeNative("GetClockHours", Macca.ResultAsInteger()))
```

See also: Macca.InvokeNative
