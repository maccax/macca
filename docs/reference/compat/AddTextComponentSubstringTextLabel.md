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

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextComponentSubstringTextLabel('MY_SPEED')
```

See also: AddTextEntry
