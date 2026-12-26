---
name: AddDecalWithParams
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddDecalWithParams

Creates a decal from a prepared description and returns its identifier.

```lua
AddDecalWithParams(decalRequest: bytes[128]): integer
```

## Parameters

- `decalRequest` (bytes[128]): Prepared decal data, including projection and appearance fields. The complete record is not confirmed yet.

## Returns

Identifier returned for the decal. Failure sentinel not confirmed yet.

See also: RemoveDecalsFromVehicle, RequestScriptedDecalTextures
