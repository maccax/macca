---
name: RequestScriptAudioBank
kind: function
category: AUDIO
status: stable
confidence: strong
---

# RequestScriptAudioBank

Loads a set of sounds ahead of time.

```lua
RequestScriptAudioBank(name: string, networked?: boolean): boolean
```

## Parameters

- `name` (string): A sound set of the game.
- `networked` (boolean): Read and ignored.

## Returns

true when there is nothing to wait for.

## Notes

Client only. The banks of the previous game are not in the game: their names load nothing. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
while not RequestScriptAudioBank('my_soundset', false) do Wait(0) end
```

See also: PlaySoundFrontend
