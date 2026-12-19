---
name: IsPedBeingStealthKilled
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedBeingStealthKilled

Checks whether the ped is the victim of a stealth kill.

```lua
IsPedBeingStealthKilled(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is the victim of a stealth kill, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedBeingStealthKilled(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
