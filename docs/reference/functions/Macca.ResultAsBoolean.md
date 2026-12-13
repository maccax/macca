---
name: Macca.ResultAsBoolean
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsBoolean

Requests a boolean result from Macca.InvokeNative.

```lua
Macca.ResultAsBoolean(): ResultMarker
```

## Returns

Marker matching the declared boolean result.

## Notes

Client only.

## Example

```lua
print(Macca.InvokeNative("IsScreenFadedOut", Macca.ResultAsBoolean()))
```

See also: Macca.InvokeNative
