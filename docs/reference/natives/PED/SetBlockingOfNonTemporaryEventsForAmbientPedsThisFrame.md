---
name: SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame
kind: native
category: PED
status: stable
confidence: strong
---

# SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame

Sets non-temporary event blocking for ambient peds for the current frame.

```lua
SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): True enables the described behavior, false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame(true)
```
