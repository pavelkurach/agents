# view-written-back-resets-fields
langs: any

When: DTO, form, API payload or projection that holds a subset of a stored record's fields converted back into the record and saved, or a field added to one side of a to/from mapping pair.
Ask: Does the write-back update the loaded record with the view's fields, or build a new record from the view and save or upsert it, so every field the view does not carry is reset to its default or null? Django `save()` without `update_fields` writes every model field, including those the view never set; Spring Data `save()` of an entity whose id is set runs JPA `merge()`, which copies every field onto the stored row, nulls included. Does a field added to the record or the view reach both directions, and does a round-trip test cover it?
Not when: the view carries every field of the record and replacement is the intended semantics.
Report as: `<write path>` rebuilds `<record>` from `<view>`, which lacks `<field>`: every save through it resets `<field>` to `<default>`, losing data no client sent; fix: load the record and apply only the view's fields, or a typed patch, with a round-trip test that a read-then-write leaves the record unchanged.
