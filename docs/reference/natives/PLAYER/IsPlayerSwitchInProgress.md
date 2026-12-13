---
name: IsPlayerSwitchInProgress
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsPlayerSwitchInProgress

Checks whether a player switch transition is under way.

```lua
IsPlayerSwitchInProgress(): boolean
```

## Returns

true if a player switch transition is under way, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsPlayerSwitchInProgress())
```

See also: RequestPlayerChangeToPerschar, CharacterIsSwitching
