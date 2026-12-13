---
name: IsPedRunningMobilePhoneTask
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedRunningMobilePhoneTask

Checks for a mobile phone task on the ped.

```lua
IsPedRunningMobilePhoneTask(ped: Ped, phoneFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `phoneFilter` (boolean): Additional task filter. false is observed. The distinction made by true remains unconfirmed. Observed values include false.

## Returns

true when the phone task matches the supplied filter.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
