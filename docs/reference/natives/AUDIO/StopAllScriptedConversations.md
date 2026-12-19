---
name: StopAllScriptedConversations
kind: native
category: AUDIO
status: stable
confidence: verified
---

# StopAllScriptedConversations

Stops scripted conversations using three stop switches.

```lua
StopAllScriptedConversations(finishLine: boolean, stopOption2: boolean = false, stopOption3: boolean = false): void
```

## Parameters

- `finishLine` (boolean): Candidate switch for waiting until the current line ends. Timing requires confirmation. Observed examples include true, false.
- `stopOption2` (boolean): Playback stop switch. Its individual effect is unresolved. Observed examples include false.
- `stopOption3` (boolean): Playback stop switch. Its individual effect is unresolved. Observed examples include false.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopAllScriptedConversations(true)
```
