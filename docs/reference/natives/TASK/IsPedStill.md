---
name: IsPedStill
kind: native
category: TASK
status: stable
confidence: verified
---

# IsPedStill

Checks whether the ped is standing still.

```lua
IsPedStill(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is standing still, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedStill(PlayerPedId()))
```

See also: IsPedWalking, IsPedStopped
