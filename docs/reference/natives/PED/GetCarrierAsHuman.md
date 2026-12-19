---
name: GetCarrierAsHuman
kind: native
category: PED
status: stable
confidence: strong
---

# GetCarrierAsHuman

Looks up the human character carrying the entity.

```lua
GetCarrierAsHuman(entity: Entity): Ped
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

Handle of the human carrying the entity, or 0 if no human carrier resolves.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCarrierAsHuman(PlayerPedId()))
```

See also: GetCarrierAsPed, GetFirstEntityPedIsCarrying
