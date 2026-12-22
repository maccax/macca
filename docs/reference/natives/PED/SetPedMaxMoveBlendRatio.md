---
name: SetPedMaxMoveBlendRatio
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedMaxMoveBlendRatio

Sets the fastest pace a ped may take, whatever its tasks ask. It stays until ResetPedMaxMoveBlendRatio.

```lua
SetPedMaxMoveBlendRatio(ped: Ped, ratio: number): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `ratio` (number): Fastest pace allowed, from 0.0 to 3.0 (no limit). Seen in game: 1.0 brings a ped that runs from 7 to 4 metres per second, it does not make it walk.

## Returns

No return value.

## Notes

Client only. Once is enough: no need to call it every frame. On the player or on a ped created by a script, the other players see it too; such a ped keeps it when another player takes it over.

## Example

```lua
SetPedMaxMoveBlendRatio(PlayerPedId(), 1.0)
```

See also: ResetPedMaxMoveBlendRatio, SetPedMinMoveBlendRatio, SetPedDesiredLocoMotionType
