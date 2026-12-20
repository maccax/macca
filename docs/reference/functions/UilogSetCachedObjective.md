---
name: UilogSetCachedObjective
kind: function
category: UILOG
status: stable
confidence: verified
---

# UilogSetCachedObjective

Writes the objective of the mission; UilogPrintCachedObjective shows it.

```lua
UilogSetCachedObjective(text: string): boolean
```

## Parameters

- `text` (string): What the player has to do, about 160 characters at most.

## Returns

true when the game took it.

## Notes

Client only. At the bottom, in the middle. There is one for the whole game: the missions of the game write in it too. Seen in game on 20/12/2026.

## Example

```lua
UilogSetCachedObjective('Follow the car to the harbour')
UilogPrintCachedObjective(5000)
```

See also: UilogPrintCachedObjective, UilogClearCachedObjective, UiFeedPostMission
