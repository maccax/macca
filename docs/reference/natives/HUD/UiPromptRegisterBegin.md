---
name: UiPromptRegisterBegin
kind: native
category: HUD
status: experimental
confidence: verified
---

# UiPromptRegisterBegin

Allocates an interaction prompt for configuration before registration.

```lua
UiPromptRegisterBegin(): integer
```

## Returns

Handle of the new prompt. Configure it, finish registration, then delete it after use.

## Notes

Client only.

See also: UiPromptDelete, UiPromptIsValid, UiPromptRegisterEnd
