# Fehlercodes der Handelsrouten

Die Zeilen aus `docs/exchange/errors.md`, unverändert übernommen (Stand: siehe `README.md`).

| Code | HTTP | From | Meaning | What to do |
| --- | --- | --- | --- | --- |
| `TRADE_ROUTES_DISABLED` | 404 | gateway, backend | The Basetool's route tool is switched off, in the web as well: every path below `/exchange/v1/trade-routes` answers this, whether a route serves it or not. Saved routes and reports stay. No `Retry-After`. | Hide the trade-route area and keep syncing every other area; try again at the next start or when the member asks. |
| `TRADE_ROUTE_DAILY_CAP` | 429 | gateway | The client started 300 trade-route jobs for the member this UTC day. `Retry-After` is the time until the next UTC day. | Tell the member; never start jobs on a timer. |
| `TRADE_ROUTE_BUDGET_EXCEEDED` | 429 | backend | The member started too many trade-route jobs in a minute, the web and every client together. `Retry-After` is sent. | Wait for `Retry-After`; start one job at a time. |
| `TRADE_ROUTE_SEARCH_BUSY` | 503 | backend | The search slot of the connected applications is taken. `Retry-After` is sent. | Wait for `Retry-After`, then start the search again. |
| `TRADE_ROUTE_LONG_SLOT_FULL` | 503 | backend | Too many trade-route searches over many stops wait. `Retry-After` is sent. | Wait for `Retry-After`, or search over fewer stops. |
| `TRADE_ROUTE_FAST_LANE_BUSY` | 503 | backend | Too many trade-route edit steps wait. `Retry-After` is sent. | Wait for `Retry-After`, then send the step again. |
| `TRADE_ROUTE_EDIT_LIMIT_REACHED` | 429 | backend | Two trade-route edit steps of the member wait or run already, from any channel. `Retry-After` is sent. | Wait for the running step, then send the next. |
| `TRADE_ROUTE_SAVED_LIMIT_REACHED` | 409 | backend | The member keeps 50 saved trade routes already; nothing was saved. | Let the member delete one first. |
| `TRADE_ROUTE_JOB_EXPIRED` | 404 | backend | The trade-route job is unknown, expired or of another member or client. | Start the job again. |
| `TRADE_ROUTE_BASE_NOT_USABLE` | 409 | backend | The named job result is no route: a job that still runs, a list of candidates or alternatives, a job without a result, an edit in flight, or an index out of range. | Name a job whose result holds the route. |
| `TRADE_ROUTE_UNKNOWN_REFERENCE` | 400 | backend | An id in a trade-route request names nothing; `errors[0].pointer` points to the first one. | Read the trade-route catalogue again and let the member pick. |
| `TRADE_ROUTE_SHIP_NOT_OFFERED` | 400 | backend | A ship type of the request is no longer offered. | Read the trade-route catalogue again and let the member pick another ship. |
| `TRADE_ROUTE_SHIP_NO_SPACESHIP` | 400 | backend | A vehicle of the request is no spaceship. | Let the member pick a ship of the trade-route catalogue. |
| `TRADE_ROUTE_SHIP_NO_QUANTUM_DRIVE` | 400 | backend | A ship of the request has no quantum drive. | Let the member pick a ship of the trade-route catalogue. |
| `TRADE_ROUTE_SHIP_DRIVE_NOT_OFFERED` | 400 | backend | A chosen quantum drive is no longer offered. | Read the trade-route catalogue again and let the member pick another drive. |
| `TRADE_ROUTE_SHIP_DRIVE_NOT_FITTING` | 400 | backend | A chosen quantum drive does not fit its ship. | Let the member pick a drive of the ship's size. |
| `TRADE_ROUTE_SHIP_CARGO_UNKNOWN` | 400 | backend | Nothing states how much a ship of the request holds. | Let the member pick another ship. |
| `TRADE_ROUTE_SHIP_NO_CARGO` | 400 | backend | A ship of the request has no room for cargo. | Let the member pick another ship. |
| `TRADE_ROUTE_SHIP_RESERVE_ABOVE_CAPACITY` | 400 | backend | A ship is to keep more SCU free than it holds. | Lower `reservedScu`. |
| `TRADE_ROUTE_DRIVE_UNKNOWN` | 400 | backend | The objective or the time limit needs a quantum drive nothing tells. | Send a `quantumDrive` for the ship, or ask for `MAX_PROFIT` without a time limit. |
| `TRADE_ROUTE_END_EXCLUDED` | 400 | backend | The start or the end terminal is excluded as well. | Take the terminal off one of the two. |
| `TRADE_ROUTE_TOO_MANY_TERMINALS` | 400 | backend | The start, the end and the forced terminals are more than the route has stops. | Raise `maxStops` or force fewer terminals. |
| `TRADE_ROUTE_STOPS_INVALID` | 400 | backend | The stop sequence is too short or too long, names a terminal twice or repeats a round trip's return. | Fix the sequence. |
| `TRADE_ROUTE_N_ABOVE_SEARCH_LIMIT` | 400 | backend | The number of stops lies above the search limit. | Ask for fewer stops. |
| `TRADE_ROUTE_SYSTEM_UNREACHABLE` | 400 | backend | The start, end and forced terminals cannot all reach each other; `starSystems` names the star systems out of reach. | Drop a terminal or an avoided connection. |
| `TRADE_ROUTE_POSITION_INVALID` | 400 | backend | The position lies outside the route; or the flight cannot take that step, trade at that stop or end there. | Fix the position, or read the flight again. |
| `TRADE_ROUTE_MARK_INVALID` | 400 | backend | A sold-out mark names a terminal that is not on the route. | Drop the mark. |
| `TRADE_ROUTE_PATH_NOT_FITTING` | 409 | backend | A taken buy-sell path has no offer on both sides in the current data. | Ask for the alternatives again. |
| `TRADE_ROUTE_BUILD_START_INVALID` | 400 | backend | A route is started by hand without a start terminal. | Send a start terminal. |
| `TRADE_ROUTE_HOLD_NOT_ALLOWED` | 400 | backend | The earlier cargo is to be held on a step that does more than append one stop. | Send `REPLAN`. |
| `TRADE_ROUTE_NOT_FOUND` | 404 | backend | The saved trade route is unknown or another member's. | Read the saved routes again. |
| `TRADE_ROUTE_SHARE_NOT_FOUND` | 404 | backend | The share code opens no trade route: it is unknown, revoked or cannot be opened. | Ask the member to check the code; do not retry. |
| `TRADE_ROUTE_NO_FLIGHT` | 404 | backend | The member flies no trade route, or the named flight, loading job or history entry is not theirs. | Read the flight and its history again. |
| `TRADE_ROUTE_FLIGHT_RUNNING` | 409 | backend | The member flies a trade route already, on whatever channel it started. | Show the running flight; abandon it first when the member asks. |
| `TRADE_ROUTE_FLIGHT_START_USED` | 409 | backend | The flight started with this `startId` has ended. | Show the flight history; make a new `startId` when the member wants to fly again. |
| `TRADE_ROUTE_TICK_OUT_OF_BOUNDS` | 400 | backend | The ship cannot have traded that much: a purchase above the free hold or the cash, a sale above the cargo aboard. | Let the member correct the quantity or the price. |
