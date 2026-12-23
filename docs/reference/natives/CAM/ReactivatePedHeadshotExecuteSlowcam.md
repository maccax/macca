---
name: ReactivatePedHeadshotExecuteSlowcam
kind: native
category: CAM
status: stable
confidence: probable
---

# ReactivatePedHeadshotExecuteSlowcam

Reactivates the slow camera associated with a ped headshot sequence.

```lua
ReactivatePedHeadshotExecuteSlowcam(ped: Ped, optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Live ped handle.
- `optionA` (boolean): First per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.
- `optionB` (boolean): Second per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReactivatePedHeadshotExecuteSlowcam(PlayerPedId(), true, true)
```

See also: IsFirstPersonAimCamActive, IsAimCamActive
