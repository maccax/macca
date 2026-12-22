---
name: ClearPedDesiredLocoMotionType
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedDesiredLocoMotionType

Gives the ped back the way of moving of its model, after SetPedDesiredLocoMotionType.

```lua
ClearPedDesiredLocoMotionType(ped: Ped): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.

## Returns

No return value.

## Notes

Client only. On the player or on a ped created by a script, the other players see the change too.

## Example

```lua
ClearPedDesiredLocoMotionType(PlayerPedId())
```

See also: SetPedDesiredLocoMotionType
