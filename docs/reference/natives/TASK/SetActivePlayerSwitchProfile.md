---
name: SetActivePlayerSwitchProfile
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetActivePlayerSwitchProfile

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Selects a profile for the current short change of character.

```lua
SetActivePlayerSwitchProfile(switchKey: Hash): void
```

## Parameters

- `switchKey` (Hash): Hash of a known transition profile.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetActivePlayerSwitchProfile(switchKey)
```
