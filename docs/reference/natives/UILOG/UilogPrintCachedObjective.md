---
name: UilogPrintCachedObjective
kind: native
category: UILOG
status: stable
confidence: verified
---

# UilogPrintCachedObjective

Requests display of the objective held in the UI log cache.

```lua
UilogPrintCachedObjective(displayOption: integer): void
```

## Parameters

- `displayOption` (integer): Integer passed to the cached-objective display routine. Its individual modes and unit are unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UilogPrintCachedObjective(0)
```

See also: UilogClearCachedObjective
