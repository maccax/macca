---
name: IsSelectedRadioActive
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsSelectedRadioActive

Checks whether the selected radio is active. An additional check of unknown purpose can be required.

```lua
IsSelectedRadioActive(skipExtraCheck: boolean): boolean
```

## Parameters

- `skipExtraCheck` (boolean): True to check only the active flag, false to require the extra check as well.

## Returns

Checks whether the selected radio is active. An additional check of unknown purpose can be required.

## Notes

Client only. Checked in game on 21/12/2026: true at the wheel with the radio on.

## Example

```lua
print(IsSelectedRadioActive(true))
```
