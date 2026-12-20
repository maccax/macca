---
name: AddTextComponentString
kind: function
category: HUD
status: stable
confidence: verified
---

# AddTextComponentString

The old name of AddTextComponentSubstringPlayerName.

```lua
AddTextComponentString(text: string): void
```

## Parameters

- `text` (string): The text. ~r~ ~g~ ~b~ ~y~ ~p~ ~o~ ~c~ colour it, ~s~ goes back, ~n~ starts a new line, ~h~ makes it bold, ~INPUT_CONTEXT~ shows the key.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

## Example

```lua
AddTextComponentString('Hello')
```

See also: AddTextComponentSubstringPlayerName
