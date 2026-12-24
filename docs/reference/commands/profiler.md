---
name: profiler
kind: command
where: server console, F8
permission: command.profiler
---

# profiler

Records every run of every resource for a few seconds, 10 by default and 120 at most, then writes a page to open in a browser: tick by tick, which resource worked, for how long, and which thread, event or file it was. Typed in the server console, it records the server scripts, and the page goes to data/profiles. Typed in the F8 console, it records the scripts of your own game, and the page goes to %LOCALAPPDATA%\macca\profiles. The page needs no Internet and sends nothing. In F8, on a server, it needs the right command.profiler, unless console_playerTools is 1.

```text
profiler [seconds]
```

## Example

```text
profiler 20
```
