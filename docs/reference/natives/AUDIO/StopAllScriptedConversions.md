---
name: StopAllScriptedConversions
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# StopAllScriptedConversions

Stops scripted conversations using three stop switches.

```lua
StopAllScriptedConversions(finishLine: boolean, stopOption2: boolean, stopOption3: boolean): void
```

## Parameters

- `finishLine` (boolean): Candidate switch for waiting until the current line ends. Timing requires confirmation. Observed examples include true, false.
- `stopOption2` (boolean): Playback stop switch. Its individual effect is unresolved. Observed examples include false.
- `stopOption3` (boolean): Playback stop switch. Its individual effect is unresolved. Observed examples include false.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
