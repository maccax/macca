---
name: SetModularHudGameMessageVariant
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudGameMessageVariant

Sets the look of the banner.

```lua
SetModularHudGameMessageVariant(variant: integer): void
```

## Parameters

- `variant` (integer): 0: white frame, black text; 1: dark frame, white text.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudGameMessageVariant(1)
```

See also: SetModularHudGameMessageText
