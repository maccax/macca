---
name: UiPromptSetRegisterHorizontalOrientation
kind: native
category: HUD
status: experimental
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

Release the registration with UiPromptClearHorizontalOrientation.

See also: UiPromptClearHorizontalOrientation
