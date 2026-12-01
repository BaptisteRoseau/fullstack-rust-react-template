# notifications_webhooks.error_details_list

An array of additional details about the error.

```jsonc
[
  {
    "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
    "value": "string",  // string, optional, The value of the field that caused the error.
    "location": "body",  // string, optional, The location of the field that caused the error. Value is `body`, `path`, or `query`.
    "issue": "string",  // string, required, The unique, fine-grained application-level error code.
    "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
  }
]
```
