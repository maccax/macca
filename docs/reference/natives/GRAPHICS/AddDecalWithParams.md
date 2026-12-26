---
name: AddDecalWithParams
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddDecalWithParams

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a decal from a prepared description and returns its identifier.

```lua
AddDecalWithParams(decalRequest: bytes[128]): integer
```

## Parameters

- `decalRequest` (bytes[128]): Prepared decal data, including projection and appearance fields. The complete record is not confirmed yet.

## Returns

Identifier returned for the decal. Failure sentinel not confirmed yet.

See also: RemoveDecalsFromVehicle, RequestScriptedDecalTextures
