---
name: IsPedSprinting
kind: native
category: TASK
status: stable
confidence: verified
---

# IsPedSprinting

Checks whether the ped is sprinting.

```lua
IsPedSprinting(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is sprinting, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedSprinting(PlayerPedId()))
```

See also: IsPedStrafing, IsPedRunning
