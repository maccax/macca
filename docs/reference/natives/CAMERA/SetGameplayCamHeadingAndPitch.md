---
name: SetGameplayCamHeadingAndPitch
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# SetGameplayCamHeadingAndPitch

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets gameplay camera heading and pitch. An option triggers an extra update.

```lua
SetGameplayCamHeadingAndPitch(heading: number, pitch: number, adjustment: number, option: boolean): void
```

## Parameters

- `heading` (number): World heading in radians.
- `pitch` (number): Vertical pitch in radians.
- `adjustment` (number): Adjustment shared by both axes, zero observed.
- `option` (boolean): Requests an extra update, exact effect unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetGameplayCamHeadingAndPitch(1.0, 1.0, 1.0, true)
```
