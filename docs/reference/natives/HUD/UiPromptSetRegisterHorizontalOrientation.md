---
name: UiPromptSetRegisterHorizontalOrientation
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptSetRegisterHorizontalOrientation

Registers a horizontal orientation for prompts.

```lua
UiPromptSetRegisterHorizontalOrientation(): uint32
```

## Returns

Registration token used to clear the horizontal orientation.

## Notes

Client only. Release the registration with UiPromptClearHorizontalOrientation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptSetRegisterHorizontalOrientation())
```

See also: UiPromptClearHorizontalOrientation
