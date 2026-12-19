---
name: SetThisScriptCanBePaused
kind: native
category: MISC
status: stable
confidence: strong
---

# SetThisScriptCanBePaused

Sets whether the current script may be paused.

```lua
SetThisScriptCanBePaused(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): True enables the named behavior. False disables it. Observed examples include false.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetThisScriptCanBePaused(true)
```
