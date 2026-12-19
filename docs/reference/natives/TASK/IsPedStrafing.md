---
name: IsPedStrafing
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedStrafing

Checks whether the ped is moving sideways in a strafe.

```lua
IsPedStrafing(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is moving sideways in a strafe, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedStrafing(PlayerPedId()))
```

See also: IsPedStopped, IsPedSprinting
