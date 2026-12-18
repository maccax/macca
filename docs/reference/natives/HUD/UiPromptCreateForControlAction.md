---
name: UiPromptCreateForControlAction
kind: native
category: HUD
status: experimental
confidence: strong
---

# UiPromptCreateForControlAction

Creates a prompt of the game for a command, in a group.

```lua
UiPromptCreateForControlAction(groupId: integer, actionHash: Hash): integer
```

## Parameters

- `groupId` (integer): The prompt group.
- `actionHash` (Hash): The game command the prompt shows (for example 0xB001E5ED).

## Returns

The prompt, or a negative value.

## Notes

Client only. Experimental: a server on your own PC, called with Macca.InvokeNative. Read in the game's code, not yet seen in game.

See also: UiPromptRegisterBegin, UiPromptSetControlAction, Unnamed_15531, UiPromptDelete
