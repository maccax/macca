---
name: IsCutscenePlaying
kind: native
category: CUTSCENE
status: stable
confidence: verified
---

# IsCutscenePlaying

Checks whether a cutscene is playing.

```lua
IsCutscenePlaying(): boolean
```

## Returns

true if a cutscene is playing, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsCutscenePlaying())
```

See also: SetControlValueNextFrame
