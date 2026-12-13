---
name: StopRenderingScriptCamsUsingCatchUp
kind: native
category: CAM
status: experimental
confidence: probable
---

# StopRenderingScriptCamsUsingCatchUp

Ends scripted-camera rendering using the gameplay camera's catch-up transition.

```lua
StopRenderingScriptCamsUsingCatchUp(catchUpOption: boolean, catchUpValue: number, blendMode: integer, finalOption: boolean): void
```

## Parameters

- `catchUpOption` (boolean): Selects one of two camera recovery paths. The visual difference is unconfirmed.
- `catchUpValue` (number): Floating-point transition setting. Its scale and unit are unconfirmed. Observed value 0.
- `blendMode` (integer): Integer transition mode. The complete mode list is unknown. Observed value 31.
- `finalOption` (boolean): Boolean transition option. Its visual effect is unconfirmed.

## Returns

No return value.

See also: IsInterpolatingFromScriptCams, IsInterpolatingToScriptCams, IsCamInterpolating
