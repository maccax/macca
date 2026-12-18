---
name: Unnamed_15531
kind: native
category: HUD
status: experimental
confidence: strong
---

# Unnamed_15531

Sets a prompt's text from a text key of the game; 0 empties it.

```lua
Unnamed_15531(prompt: integer, labelHash: Hash): void
```

## Parameters

- `prompt` (integer): A prompt returned by UiPromptRegisterBegin or UiPromptCreateForControlAction.
- `labelHash` (Hash): The key of a text of the game (free text is not possible yet).

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called with Macca.InvokeNative. Read in the game's code, not yet seen in game.

See also: UiPromptRegisterBegin, UiPromptSetControlAction, UiPromptRegisterEnd

Nobody knows its real name yet: `Unnamed_15531` is a placeholder. An idea? Open an issue.
