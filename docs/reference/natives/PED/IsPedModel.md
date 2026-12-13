---
name: IsPedModel
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedModel

Checks whether the ped uses the supplied model identifier.

```lua
IsPedModel(ped: Ped, modelId: int64): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `modelId` (int64): 64-bit model identifier, as returned by GetEntityModel for a matching world entity.

## Returns

true if the ped uses the supplied model identifier, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
