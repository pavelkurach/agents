# event-apply-not-deterministic
langs: any

When: Event-sourcing apply, reducer, projector or aggregate rehydration added or changed, or a projection rebuilt by replaying stored events.
Ask: Does the code that folds an event into state read anything besides the state and the event — the current time, a random or fresh id, configuration, a feature flag, a lookup of current data in another table or service? Replay and rebuild run it again later and produce different state than when the event first applied. Is every such value captured in the event when it is recorded? Does the projector send email, call APIs or publish, which a rebuild repeats?
Report as: `<projector>` reads `<now / flag / current lookup>` while applying `<event>`: replaying the log rebuilds `<state>` with `<different value>` than the one users saw, and audits or temporal queries disagree with history; fix: record `<value>` in the event when it is emitted, and keep apply a pure function of state and event, with side effects in a separate handler that does not run on replay.
