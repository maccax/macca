---
name: UilogClearCachedObjective
kind: native
category: UILOG
status: stable
confidence: strong
---

# UilogClearCachedObjective

Clears the objective cached for display by the UI log.

```lua
UilogClearCachedObjective(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UilogClearCachedObjective()
```

See also: UilogPrintCachedObjective
