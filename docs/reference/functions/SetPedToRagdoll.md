---
name: SetPedToRagdoll
kind: function
category: PED
status: stable
confidence: verified
---

# SetPedToRagdoll

Makes a ped fall.

```lua
SetPedToRagdoll(ped: Ped, duration: integer, longest?: integer): boolean
```

## Parameters

- `ped` (Ped): The ped.
- `duration` (integer): How long they stay down at least, in milliseconds.
- `longest` (integer): At most; the same by default.

## Returns

true when the request is accepted.

## Notes

Client only. The next arguments of the previous game are read and do nothing. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetPedToRagdoll(PlayerPedId(), 2000, 2000)
```

See also: IsPedRagdoll, SetPedCanRagdoll
