---
name: Macca.Float
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.Float

Marks a numeric argument as a single-precision float for a native call.

```lua
Macca.Float(value: number): FloatArgument
```

## Parameters

- `value` (number): Finite value representable by a 32-bit floating-point number.

## Returns

An opaque float argument marker.

## Notes

Client only.

## Example

```lua
local function setHeading(ped)
    Macca.InvokeNative("SetEntityHeading", ped, Macca.Float(90.0))
end
```

See also: CreateThread
