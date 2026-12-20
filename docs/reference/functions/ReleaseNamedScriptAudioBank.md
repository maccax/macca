---
name: ReleaseNamedScriptAudioBank
kind: function
category: AUDIO
status: stable
confidence: strong
---

# ReleaseNamedScriptAudioBank

Lets go of a set of sounds.

```lua
ReleaseNamedScriptAudioBank(name: string): void
```

## Parameters

- `name` (string): The name.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
ReleaseNamedScriptAudioBank('my_soundset')
```

See also: RequestScriptAudioBank
