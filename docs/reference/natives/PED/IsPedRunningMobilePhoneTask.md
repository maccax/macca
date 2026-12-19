---
name: IsPedRunningMobilePhoneTask
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedRunningMobilePhoneTask

Checks for a mobile phone task on the ped.

```lua
IsPedRunningMobilePhoneTask(ped: Ped, phoneFilter: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `phoneFilter` (boolean): Additional task filter. false is observed. The distinction made by true remains unconfirmed. Observed values include false.

## Returns

true when the phone task matches the supplied filter.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedRunningMobilePhoneTask(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
