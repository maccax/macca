---
name: UiPromptCreateForControlAction
kind: native
category: HUD
status: stable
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

Client only. Read in the game's code, not yet seen in game. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UiPromptCreateForControlAction(0, actionHash))
```

See also: UiPromptRegisterBegin, UiPromptSetControlAction, UiPromptSetText, UiPromptDelete
