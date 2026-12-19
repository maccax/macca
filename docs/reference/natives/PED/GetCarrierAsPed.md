---
name: GetCarrierAsPed
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCarrierAsPed(PlayerPedId()))
```

See also: GetCarrierAsHuman, GetFirstEntityPedIsCarrying
