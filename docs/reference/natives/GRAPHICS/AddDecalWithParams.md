---
name: AddDecalWithParams
kind: native
category: GRAPHICS
status: experimental
confidence: guess
---

# AddDecalWithParams

Creates a decal from a prepared description and returns its identifier.

```lua
AddDecalWithParams(decalRequest: decal input): integer
```

## Parameters

- `decalRequest` (decal input): Prepared decal data, including projection and appearance fields. The complete record is unconfirmed.

## Returns

Identifier returned for the decal. Failure sentinel unconfirmed.

## Notes

A compatible binding for the game object or writable output is required.

See also: RemoveDecalsFromVehicle, RequestScriptedDecalTextures
