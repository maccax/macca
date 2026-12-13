---
name: RequestScriptedDecalTextures
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RequestScriptedDecalTextures

Requests the textures needed for the specified type of scripted decal.

```lua
RequestScriptedDecalTextures(decalType: integer): void
```

## Parameters

- `decalType` (integer): Registered decal type whose textures are required.

## Returns

No return value.

## Notes

Client only.

See also: AddDecalWithParams, RemoveDecalsFromVehicle
