---
name: SetPedMeleeAction
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMeleeAction

Requests a known action during an active melee fight. True means the request was sent, without guaranteeing execution.

```lua
SetPedMeleeAction(ped: Ped, actionHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `actionHash` (Hash): Likely a 32-bit key for the melee action.

## Returns

Whether the requested change was accepted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetPedMeleeAction(PlayerPedId(), actionHash))
```

See also: DoesEntityExist, IsEntityAPed
