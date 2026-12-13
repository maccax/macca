---
name: GetPedRegisterProp
kind: native
category: PED
status: experimental
confidence: probable
---

# GetPedRegisterProp

Looks up a prop registered to the ped, optionally detaching it.

```lua
GetPedRegisterProp(ped: Ped, propHash: Hash, detachProp: boolean): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `propHash` (Hash): Identifier of the registered prop.
- `detachProp` (boolean): true requests the detach path. false only looks up the prop.

## Returns

Handle of the registered prop, or 0 if the lookup fails.

## Notes

Experimental.

See also: GetPedLastDroppedHat
