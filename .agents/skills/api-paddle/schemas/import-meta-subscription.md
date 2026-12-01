# ImportMetaSubscription

Import information for the subscription entity. `null` if this entity is not
imported.

```jsonc
{
  "external_id": null,  // any, optional
  "imported_from": "string"  // string, required, minLength: 1, maxLength: 200, Name of the platform or provider where this entity was imported from.
}
```
