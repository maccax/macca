---
name: ReactivatePedHeadshotExecuteSlowcam
kind: native
category: CAM
status: experimental
confidence: probable
---

# ReactivatePedHeadshotExecuteSlowcam

Reactivates the slow camera associated with a ped headshot sequence.

```lua
ReactivatePedHeadshotExecuteSlowcam(ped: Ped, optionA: boolean, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Live ped handle.
- `optionA` (boolean): First per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.
- `optionB` (boolean): Second per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.

## Returns

No return value.

See also: IsFirstPersonAimCamActive, IsAimCamActive
