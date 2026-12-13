---
name: Macca.InvokeNative
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.InvokeNative

Calls a native of the game by its name, with its declared argument types.

```lua
Macca.InvokeNative(name: string, ...: any): any?
```

## Parameters

- `name` (string): Name of the native.
- `...` (any): Arguments in signature order followed by at most one matching result marker.

## Returns

The declared result when a matching marker is supplied. Without a marker no values are returned.

## Notes

Client only. Use a named global for automatic result conversion. A return marker must match the declared native result exactly.

## Example

```lua
local ped = PlayerPedId()
local p = Macca.InvokeNative("GetEntityCoords", Macca.EntityRef(ped), true, Macca.ResultAsVector())
print(p.x, p.y, p.z)
```

See also: Macca.EntityRef, Macca.Float, Macca.ResultAsVector
