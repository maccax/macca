---
name: IsPedCarryingSomething
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsPedCarryingSomething

Checks whether the ped is carrying something. Returns false if the entity cannot be found.

```lua
IsPedCarryingSomething(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Carrier to check, usually a ped.

## Returns

Boolean. Tests a property of a resolved dynamic entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedCarryingSomething(PlayerPedId()))
```

See also: GetEntitySpeed
