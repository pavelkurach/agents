# smart-constructor-bypassed
langs: any

When: Type given a validating or normalizing constructor or factory (`new`, `create`, `of`, `parse`, `__post_init__`, a validator), or such a type given a deserializer, `copy`, builder or ORM mapping.
Ask: List every way to obtain an instance and check each runs the check: a public raw constructor or public fields; a derived deserializer (Rust `#[derive(Deserialize)]` fills fields directly unless `#[serde(try_from = "…")]` routes it through `TryFrom`); Kotlin data class `copy()`, public even when the constructor is private unless the class has `@ConsistentCopyVisibility` or the module `-Xconsistent-data-class-copy-visibility` (through Kotlin 2.4 the compiler only warns); Pydantic `model_construct()`; an ORM load (SQLAlchemy does not call `__init__` on rows it loads). Do readers trust the type without re-checking?
Not when: every path goes through one function that runs the check, and the raw constructor is private.
Report as: `<type>` checks `<invariant>` in `<smart constructor>`, but `<path>` builds it without that check: `<input / stored row>` yields an instance that violates it, and `<reader>` trusts it; fix: make the raw constructor private and route `<path>` through the check (`serde(try_from)`, a private constructor with consistent copy visibility, validation on load).
