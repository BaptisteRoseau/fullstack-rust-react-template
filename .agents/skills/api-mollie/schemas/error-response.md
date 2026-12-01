# error-response

An error response object.

```jsonc
{
  "status": 404,  // integer, required, min: 400, max: 599, The status code of the error message. This is always the same code as the status code of the HTTP message itself.
  "title": "Not Found",  // string, required, The HTTP reason phrase of the error. For example, for a `404` error, the `title` will be `Not Found`.
  "detail": "The resource does not exist",  // string, required, A detailed human-readable description of the error that occurred.
  "field": "description",  // string, optional, If the error was caused by a value provided by you in a specific field, the `field` property will contain the name of the field that caused the issue.
  "_links": {
    "documentation": {
      "href": "https://docs.mollie.com/errors",  // string, required
      "type": "text/html"  // string, required
    }
  }
}
```
