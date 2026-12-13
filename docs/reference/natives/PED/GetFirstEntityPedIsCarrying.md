---
name: GetFirstEntityPedIsCarrying
kind: native
category: PED
status: experimental
confidence: strong
---

# GetFirstEntityPedIsCarrying

Returns the first entity carried by the ped.

```lua
GetFirstEntityPedIsCarrying(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

The first carried entity’s handle, or 0 if none is available.

## Notes

Client only.

See also: GetCarrierAsHuman, GetCarrierAsPed
