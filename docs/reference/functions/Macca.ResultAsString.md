---
name: Macca.ResultAsString
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ResultAsString

Requests a string result from Macca.InvokeNative.

```lua
Macca.ResultAsString(): ResultMarker
```

## Returns

Marker matching the declared string result.

## Notes

Client only.

## Example

```lua
local function readText(registeredName, ...)
    local args = {...}
    args[#args + 1] = Macca.ResultAsString()
    return Macca.InvokeNative(registeredName, table.unpack(args))
end
```

See also: Macca.InvokeNative
