---
name: GetPedRegisterProp
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedRegisterProp

Looks up a prop registered to the ped, optionally detaching it.

```lua
GetPedRegisterProp(ped: Ped, propHash: Hash, detachProp: boolean = false): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `propHash` (Hash): Identifier of the registered prop.
- `detachProp` (boolean): true requests the detach path. false only looks up the prop.

## Returns

Handle of the registered prop, or 0 if the lookup fails.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedRegisterProp(PlayerPedId(), propHash))
```

See also: GetPedLastDroppedHat
