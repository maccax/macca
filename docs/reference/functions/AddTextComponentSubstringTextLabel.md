---
name: AddTextComponentSubstringTextLabel
kind: function
category: HUD
status: stable
confidence: strong
---

# AddTextComponentSubstringTextLabel

Adds a kept text to the one being made.

```lua
AddTextComponentSubstringTextLabel(key: string): void
```

## Parameters

- `key` (string): A name given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextComponentSubstringTextLabel('MY_SPEED')
```

See also: AddTextEntry
