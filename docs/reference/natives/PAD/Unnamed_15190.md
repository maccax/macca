---
name: Unnamed_15190
kind: native
category: PAD
status: experimental
confidence: strong
---

# Unnamed_15190

Resolves a control in the selected input group and clears a pair of state words for its matching bindings. A binding with an absolute input magnitude of at least one millionth can also have a flag set. The duration is unconfirmed.

```lua
Unnamed_15190(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group. Callers use 0 and 2. Observed values (0, 2).
- `controlHash` (Hash): Hash identifying a control action in the input group. Observed values (0xF8982F00, 0xAC4BD4F1, 0x9B995AE2, INPUT_HUD_QUICK_SELECT_QUICK_USE_PRIMARY (0x2401939B), INPUT_HUD_QUICK_SELECT_QUICK_USE_SECONDARY (0xE356F3E4), INPUT_GAME_MENU_OPTION (0xFBD7B3E6)).

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15190` is a placeholder. An idea? Open an issue.
