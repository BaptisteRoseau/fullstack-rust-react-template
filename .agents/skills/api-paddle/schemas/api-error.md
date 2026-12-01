# ApiError

Represents an error.

```jsonc
{
  "type": "string",  // string, required, Type of error encountered.
  "code": "string",  // string, required, Short snake case string that describes this error. Use to search the error reference.
  "detail": "string",  // string, required, Some information about what went wrong as a human-readable string.
  "documentation_url": "string",  // string, format: uri, required, Link to a page in the error reference for this specific error.
  "errors": [  // array of ErrorItem, optional
    {
      "field": "string",  // string, required, Field where validation error occurred.
      "message": "string"  // string, required, Information about how the field failed validation.
    }
  ]
}
```
