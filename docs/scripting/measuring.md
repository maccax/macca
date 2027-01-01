# Finding what is slow

Press **F8** in the game. The buttons at the top of the console each open a panel on the right of the screen. A panel stays there when you close the console, so you can play and watch it. Closed, a tool
measures nothing and costs nothing.

| Button | Command | What it answers |
|---|---|---|
| Resources | `resmon 1` | Which script takes the time? |
| Frame rate | `framegraph 1` | Does the game run evenly, or does it stutter? |
| Network | `netgraph 1` | Is it the connection? |
| Events | `eventmon 1` | What do my scripts send, how often, and how much? |
| Pages | `pagemon 1` | Which web page takes the time, and in which function? |
| Script profile | `profiler 10` | Which tick, which event, which line? No panel: it records, then writes a page |

The same command with `0` closes the panel. `framegraph`, `netgraph`, `eventmon` and `pagemon` alone switch it on and off.

**Events**, **Pages** and **Script profile** show the names of your events and functions. On a server, only those who have the right to their commands see these three buttons: `command.eventmon`, `command.pagemon`,
`command.profiler`, and an administrator has them all ([how to make one](../server/opening.md#giving-someone-admin-rights)). `setr console_playerTools 1` gives them to every player.

A line in pink is above a threshold: a resource above 0.5 ms on average or 2 ms at once (2.5 and 10 ms on the server), an event sent more than 30 times or 64 KB per second, a page above 50 ms per second. It says
how much, not that something is wrong: a garage may load its list once.

When the **Resources** panel cannot show them all, it keeps those that took the most time over the last five seconds, still sorted by name, and says how many are left out. A resource in pink is always shown.

## The game stutters

Open **Frame rate** and **Resources** together. Each column of the graph is one frame of the game, the last one on the right; the two lines are 30 and 60 frames per second. A pink column is a hitch: a frame
half as long again as the others.

- Pink columns at regular intervals, and one resource whose `max` jumps at the same time: it does all its work in a single frame.
- Columns that are all high: the game itself is slow here, or a resource works in every frame: its average in **Resources** says which. Nobody feels a resource under 0.1 ms.
- Nothing in **Resources**: the time goes elsewhere, often into a page that repaints constantly (open **Pages**), or into models being loaded.

## A page is heavy

Open **Pages**. Every open page has its line: the milliseconds it takes out of each second, the animations it is running, how many elements it holds, and the function where most of the time goes.

- Many frames painted per second while nothing moves on the screen: an animation never ends, or a loop calls `requestAnimationFrame`. Every repaint also costs the game.
- A page that works when nobody uses it: it receives messages. **Events** counts them, under the name of its resource.
- Tens of thousands of elements: the page pays for all of them, even those scrolled out of sight.

The pages run in a program of their own: a heavy one slows the other pages first, then the game.

## Something is late, or players jump around

Open **Network**. The first line gives the ping (the round trip to the server) and the share of packets lost over the last two seconds; the graph is what you receive, over the last minute.

- Losses above 1 or 2 %, or a ping that swings: it is the line of this player, or the machine of the server. When every player sees it, it is the server.
- Sudden walls in the graph: something is sent all at once. **Events** says what.

## Too much goes through the network

Open **Events**. The heaviest of the last two seconds comes first.

- `received` comes from the server, `sent` goes to it, `page` is a message from a script to its own page (`SendNUIMessage`), under the name of its resource.
- A few hundred kilobytes in one event hold back everything behind it. [`TriggerLatentClientEvent`](../reference/functions/TriggerLatentClientEvent.md) is the one that does not.

## Which tick, which event, which line

The last button, **Script profile**, records ten seconds of your own game. `profiler 20`, in the server console or in F8, records every run of every resource for 20 seconds. Do meanwhile what is slow. It then writes a page and says where: open it in a browser. It shows each tick, the
resources that worked in it and in which order, and for each run the thread, the event or the file, and the line where it stopped.

In the console it records the server's scripts; in F8, those of your own game. The page works without Internet and sends nothing: give it to whoever helps you.

## On the server

The **Resources** page of the [web console](../server/console.md) shows all of this at once: which resource is heavy, in time and on the network, and at the press of a button the line of script and the event behind it. The
same answer in the server console:

```
why garage
```

For ten seconds the server notes everything this resource does and sends, then says what took the time and what went to the players, the heaviest first.

`resmon` in the server console lists every resource with its time. Three measures matter: the average, the longest tick, and the memory.

`eventmon 10` in the same console counts for ten seconds what each resource sends to the players, then lists the heaviest events and states: how many times per second, to how many players, and how many kilobytes that
makes in all. An event of 2 KB sent ten times per second is little for one player; to two hundred of them, it is 4 MB per second. The last line gives what the whole server sent, so you know whether your resources are to
blame at all: the rest is the synchronisation of the game, the files and the connection itself.

A state that did not change is not sent again. `(arrivals)` is what players receive when they join: every state of the server, at once.

A resource that blocks the server for too long is named in the console, with the line of the script that was running. To follow a server over days, see [metrics.md](../server/metrics.md).
