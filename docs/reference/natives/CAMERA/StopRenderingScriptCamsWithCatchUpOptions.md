---
name: StopRenderingScriptCamsWithCatchUpOptions
kind: native
category: CAMERA
status: stable
confidence: verified
---

# StopRenderingScriptCamsWithCatchUpOptions

Requests a camera transition back to gameplay with catch-up. The last two options are passed separately and also control a shared switch.

```lua
StopRenderingScriptCamsWithCatchUpOptions(enabled: boolean, amount: number, blendMode: integer, flags: integer, option: integer = 0): void
```

## Parameters

- `enabled` (boolean): Switch passed to the operation.
- `amount` (number): Camera catch-up value, unit unknown.
- `blendMode` (integer): Blend mode, observed value of thirty-one.
- `flags` (integer): Option bits passed to the operation. Their complete mapping is not known yet.
- `option` (integer): Selects an option of the operation. Signed 32-bit input. Which values are valid is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopRenderingScriptCamsWithCatchUpOptions(true, 1.0, 0, 0, 0)
```
