---
name: UiPromptClearHorizontalOrientation
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptClearHorizontalOrientation

Clears a registered horizontal prompt orientation.

```lua
UiPromptClearHorizontalOrientation(orientationId: integer): void
```

## Parameters

- `orientationId` (integer): Registration token from UiPromptSetRegisterHorizontalOrientation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UiPromptClearHorizontalOrientation(0)
```

See also: UiPromptSetRegisterHorizontalOrientation
