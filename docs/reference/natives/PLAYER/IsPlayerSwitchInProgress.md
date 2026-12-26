---
name: IsPlayerSwitchInProgress
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsPlayerSwitchInProgress

Checks whether the player is changing from one character to another (a "player switch").

```lua
IsPlayerSwitchInProgress(): boolean
```

## Returns

true while the player is changing character, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsPlayerSwitchInProgress())
```

See also: RequestPlayerChangeToPerschar, CharacterIsSwitching
