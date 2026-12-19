---
name: GetFirstEntityPedIsCarrying
kind: native
category: PED
status: stable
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

The first carried entity's handle, or 0 if none is available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetFirstEntityPedIsCarrying(PlayerPedId()))
```

See also: GetCarrierAsHuman, GetCarrierAsPed
