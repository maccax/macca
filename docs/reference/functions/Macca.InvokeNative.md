---
name: Macca.InvokeNative
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.InvokeNative

Invokes a known game native with its declared argument types. An experimental native needs experimental access and the invocation ID for the running version.

```lua
Macca.InvokeNative(invocationId: string | integer, ...: any): any?
```

## Parameters

- `invocationId` (string | integer): Registered native name for ordinary calls or a version-specific invocation identifier. Catalogue hashes identify entries for lookup only.
- `...` (any): Arguments in signature order followed by at most one matching Citizen result marker.

## Returns

The declared result when a matching marker is supplied. Without a marker no values are returned.

## Notes

Client only. Use a named global for automatic result conversion. A return marker must match the declared native result exactly.

## Example

```lua
local ped = PlayerPedId()
local p = Macca.InvokeNative("GetEntityCoords", ped, true, Macca.ResultAsVector())
print(p.x, p.y, p.z)
```

See also: Macca.EntityRef, Macca.Float, Macca.ResultAsVector
