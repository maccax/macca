---
name: GetCarrierAsPed
kind: native
category: PED
status: experimental
confidence: strong
---

# GetCarrierAsPed

Returns the ped carrying the specified entity.

```lua
GetCarrierAsPed(entity: Entity): Ped
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

Handle of the carrying ped, or 0 when no carrier resolves.

## Notes

Client only.

See also: GetCarrierAsHuman, GetFirstEntityPedIsCarrying
