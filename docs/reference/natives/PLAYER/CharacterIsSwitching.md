---
name: CharacterIsSwitching
kind: native
category: PLAYER
status: stable
confidence: verified
---

# CharacterIsSwitching

Checks whether a story character switch is in progress.

```lua
CharacterIsSwitching(): boolean
```

## Returns

true if a story character switch is in progress, otherwise false.

## Notes

Client only.

## Example

```lua
print(CharacterIsSwitching())
```

See also: IsPlayerSwitchInProgress, ChangePlayerToPed
