---
name: ShakeScriptGlobal
kind: native
category: CAM
status: stable
confidence: verified
---

# ShakeScriptGlobal

Starts a global script camera shake.

```lua
ShakeScriptGlobal(shakeHash: Hash, amplitude: number): void
```

## Parameters

- `shakeHash` (Hash): Shake preset hash.
- `amplitude` (number): Shake intensity.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: IsScriptGlobalShaking turns true ('HAND_SHAKE', 3.0).

## Example

```lua
-- three seconds of a view held by hand
CreateThread(function()
    ShakeScriptGlobal('HAND_SHAKE', 3.0)
    Wait(3000)
    StopScriptGlobalShaking(false)
end)
```
