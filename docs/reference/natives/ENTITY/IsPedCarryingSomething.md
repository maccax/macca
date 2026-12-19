---
name: IsPedCarryingSomething
kind: native
category: ENTITY
status: experimental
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

Experimental client call.

See also: GetEntitySpeed
