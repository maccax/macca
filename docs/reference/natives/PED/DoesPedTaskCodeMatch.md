---
name: DoesPedTaskCodeMatch
kind: native
category: PED
status: stable
confidence: strong
---

# DoesPedTaskCodeMatch

Checks whether the value recorded by a ped task matches the supplied code.

```lua
DoesPedTaskCodeMatch(ped: Ped, code: integer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `code` (integer): Expected code on the ped's task.

## Returns

Boolean. Checks whether the value recorded by a ped task matches the supplied code.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPedTaskCodeMatch(PlayerPedId(), 0))
```

See also: IsPedShooting
