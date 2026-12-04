# Scaling

## Several instances

The app process keeps no state between requests, so it scales out: run several copies behind a load balancer or CDN
and any of them can serve any request.

| State | Where it lives | Set by |
| --- | --- | --- |
| Sessions | Postgres | `SESSION_DRIVER=database` |
| Cache and rate-limit counters | Postgres | `CACHE_STORE=database` |
| Queued jobs | Postgres | `QUEUE_CONNECTION=database` |
| Data | Postgres | `DATABASE_URL` |

Queue workers (`cargo run -- queue:work`, or `laravel queue:work`) can run as their own processes or machines.

## Rate limiting

The login handler allows 5 failed attempts per minute for each combination of email and IP. It counts only
failures and resets on a successful login, then answers `429` once the limit is reached.

The counters live in the cache store, not in the process. The framework's in-memory store is only meant for
development and tests; the database and Redis stores share their counters across every app server, which is what
this app uses. So the limit holds however many instances run.

The framework can also throttle whole route groups, per user, per IP, per custom key such as an organization, or
globally.

### At the edge or in the app?

Both, because they stop different things:

| | Edge (CDN, WAF) | App |
| --- | --- | --- |
| Knows | IP, path, headers | The user, their organization, role and plan |
| Good for | Floods, bots, crude abuse, before it costs anything | "5 failed logins for this email", "N requests a minute per organization", per-plan quotas |

Behind a CDN or load balancer, configure the framework's trusted proxies, so the client's real IP is used.
Otherwise every request appears to come from the proxy and all users share one IP-based counter.

## What to change as it grows

1. **Move hot shared state to Redis.** Postgres currently holds the data and also sessions, cache, counters and
   jobs. The `redis` feature is already enabled, so moving sessions, cache and rate limiting is configuration.
2. **Add read replicas** for list pages and the dashboard once reads dominate.
3. **Publish events to a broker.** `LaravelEventPublisher` runs listeners in the same process. For other services or
   instances to react, implement `EventPublisher` on a queue or broker; no module changes.
4. **Order numbers.** The next number is the highest so far plus one, guarded by a unique index. Two orders created
   at the same moment in one organization make one fail; at volume this wants a per-organization sequence or a
   retry.
5. **Cache the dashboard.** Its figures are a handful of count and sum queries on every visit; at volume they should
   be cached briefly or kept as running totals.
