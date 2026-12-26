---
name: RequestPedPhoneInteractionEnd
kind: native
category: PED
status: stable
confidence: strong
---

# RequestPedPhoneInteractionEnd

Asks the ped to end the phone interaction.

```lua
RequestPedPhoneInteractionEnd(ped: Ped, optionA: boolean, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `optionA` (boolean): Selects the alternate processing path.
- `optionB` (boolean): Requests an extra reset with the first option.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestPedPhoneInteractionEnd(PlayerPedId(), true, true)
```
