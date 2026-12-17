---
name: server_tickBusyWaitMs
kind: convar
set_with: set (server only)
default: 5
read_by: server
---

# server_tickBusyWaitMs

On Windows, the end of each script tick's wait is spent spinning, in milliseconds. 5: ticks within 5 ms for about 5 % of a core; 10: within 0.1 ms for about 40 %; 0: no spinning (up to 10 ms late, almost free).

## Values

0 to 20 (ms)

## Example

```cfg
set server_tickBusyWaitMs 5
```
