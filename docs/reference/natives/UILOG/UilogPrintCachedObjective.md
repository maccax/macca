---
name: UilogPrintCachedObjective
kind: native
category: UILOG
status: stable
confidence: verified
---

# UilogPrintCachedObjective

Shows the objective written by UilogSetCachedObjective.

```lua
UilogPrintCachedObjective(durationMs: integer): void
```

## Parameters

- `durationMs` (integer): How long it stays, in milliseconds. 0 does not count down.

## Returns

No return value.

## Notes

Client only. Call it once: each call starts the time again. Seen in game on 20/12/2026.

## Example

```lua
UilogSetCachedObjective('Follow the car to the harbour')
UilogPrintCachedObjective(5000)
```

See also: UilogSetCachedObjective, UilogClearCachedObjective
