# The web console of the server

For whoever changes the page or its server. To use it: [docs/server/console.md](../server/console.md).

Three programs talk: the **server**, its **watchdog** (the same program, which starts it with `--child`: `server/src/watchdog.rs`) and the
**page** (`apps/server-console`, built into `server/crates/macca-console/page`, inside the program). The watchdog holds the page: it still
answers when the server is stopped, stuck or crashed. With `--no-watchdog` there is no web console.

One JSON line per message. A message you do not know is ignored: one version may say more than the other. Times in microseconds, sizes in
bytes, rates per second, hours in milliseconds since 1970.

## The server and its watchdog

Two anonymous pipes (`server/src/panel/tubes.rs`), given to the server by `--panel <read>:<write>`: their numbers. No port, no file.

| From the server | When |
|---|---|
| `{"hello":{"name":...,"version":...,"slots":200,"commands":["ban",...]}}` | at the start, then when one of them changes |
| `{"alive":{"players":143,"waiting":4}}` | every second in which the scripts' thread worked. Silent for a minute, the server is said to be stuck; five while it starts |
| `{"numbers":{"busy":0.38,"longest":13800,"sent":{"resources":...,"game":...,"files":...},"trip":45,"lost":0.002,"memory":...}}` | every second, when somebody is looking; the same measures as `/metrics` |
| `{"resources":[{"name":"garage","state":"started","mean":5120,"longest":11020,"memory":...,"sent":...,"errors":3}]}` | with `numbers`; `state`: `started`, `stopped`, or `failed` when its manifest cannot be read; `errors`: the last twenty-four hours |
| `{"why":{"resource":"garage","seconds":10,"time":[{"where":"sv.lua:212","kind":"thread","rate":50,"each":4610,"share":0.9}],"sends":[{"name":"garage:list","kind":"event","rate":12,"players":143,"bytes":...}]}}` | the `why` command is done, wherever it came from |

| From the watchdog | What it does |
|---|---|
| `{"do":"command","line":"restart garage"}` | as if typed in the window of the server, with its rights (`Console::run`, `server/src/console.rs`) |
| `{"do":"watch","on":true}` | somebody is looking: `numbers` and `resources` start, and what each resource sends is counted |
| `{"do":"why","resource":"garage","seconds":10}` | the `why` command |
| `{"do":"stop"}` | like `quit`. The watchdog knows whether to start it again; after twenty seconds, it cuts a server that no longer listens |

A stuck server no longer reads its pipe: a thread of its own writes there, and the watchdog never waits for it.

**The lines of the console do not go this way**: the watchdog reads them in the log (`data/logs/server-<day>.log`,
`server/src/panel/tail.rs`), where the secrets are already masked. So the page also shows what the server said before it refused a setting,
or just before a crash. A message of several lines makes one, cut at 2,000 characters.

## The watchdog and the page

`http://127.0.0.1:<console_port>`, never another address (`server/crates/macca-console`; what the page sees and asks for:
`server/src/panel/here.rs`).

- `GET /` and its files: the page, the same for everybody. It says nothing about the server, and its content policy takes no script from
  elsewhere.
- `POST /api/link` `{"machine":...}` gives `{"link":...}`: whoever can read `data/console.key` (`<port> <proof>`) is on the machine, with the
  account of the server. This file is new at each start. `macca-server --console` does this, then opens `http://127.0.0.1:<port>/#key-<link>`:
  what follows the `#` is in no request, and the page takes it out of the address.
- `POST /api/enter` `{"key":...}` gives `{"token":...}`: a link works once, for five minutes; a token lives as long as the page is open, then
  twelve hours. Both are kept in memory.
- Then, `Authorization: Bearer <token>` on everything else. **No cookie**: the one of `127.0.0.1` goes to every web program of the machine,
  whatever its port, and another site can have it sent.
- `GET /api/stream`: the news. First `{"all":{...}}`, everything the page shows; then each change: `status`, `numbers`, `resources`, `day`,
  `measuring`, `why`, `lines`, `deeds`. An empty line every ten seconds says that it is alive. A page that is too slow gets `all` again. `all`
  also has `whys`, the last measure of each resource (sixteen at most).
- `POST /api/ask`: `{"do":"command","line":...}`, `{"do":"restart"|"stop"|"start"}`, `{"do":"why","resource":...}`. 409 when it makes no sense
  now (stopping a stopped server, a second measure). There, the command `quit` means `stop`: the server stops, the page stays to start it.
- `GET /api/report/<name>`: a crash report, by its exact name in the folder, never by a path. The server keeps the last five: 404 for an older one.
- `Host` must be `127.0.0.1:<port>` or `localhost:<port>`, or the answer is 403: a site can make its own name point at this machine. The same
  goes for `Origin`.

| What somebody did, or what happened to the server (`deeds`) | |
|---|---|
| `entry`, `command`, `restart`, `stop`, `start` | done from a page |
| `crash` | it stopped by itself, and comes back five seconds later; `report`: its report. During these five seconds, "restart" starts it at once, "stop" keeps it stopped |
| `gave_up` | more than five crashes in ten minutes: it is not started again |
| `settings` | a refused setting: it did not start |
| `stuck` | silent for a minute |

After `gave_up` and `settings`, an open page keeps the hand: it starts the server once the cause is fixed. With no page open, the program ends
with its error code, as it does without a web console.

**Who can do what.** Nobody on the network sees the page: it only listens to this machine. Whoever enters with the link has the rights of the
console of the machine: they can already type what they want in the window of the server. Everything done is written in
`data/logs/console-<year>-<month>.jsonl`, kept for at least thirty days, with the values of `secrets.cfg` masked as they are in the log.
