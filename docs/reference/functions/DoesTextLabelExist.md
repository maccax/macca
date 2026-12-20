---
name: DoesTextLabelExist
kind: function
category: HUD
status: stable
confidence: strong
---

# DoesTextLabelExist

Tells whether a text exists under this name.

```lua
DoesTextLabelExist(key: string): boolean
```

## Parameters

- `key` (string): A name given to AddTextEntry.

## Returns

true when this resource or the game has it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(DoesTextLabelExist('MY_SPEED'))
```

See also: AddTextEntry
