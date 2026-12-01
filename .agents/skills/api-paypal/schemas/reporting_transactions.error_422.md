# reporting_transactions.error_422

The requested action cannot be performed and may require interaction with APIs
or processes outside of the current request. This is distinct from a 500
response in that there are no systemic problems limiting the API from performing
the request.

```jsonc
{
  "name": "UNPROCESSABLE_ENTITY",  // string, optional, enum: "UNPROCESSABLE_ENTITY"
  "message": "The requested action could not be performed, semantically incorrect, or failed business validation.",  // string, optional, enum: "The requested action could not be performed, semantically incorrect, or failed business validation."
  "details": [  // array of reporting_transactions.error_details, optional
    {
      "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, The value of the field that caused the error.
      "location": "body",  // string, optional, enum: "body", "path", "query", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, The unique, fine-grained application-level error code.
      "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "debug_id": "string",  // string, optional, The PayPal internal ID. Used for correlation purposes.
  "links": [  // array of reporting_transactions.error_link_description, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 20000, pattern: "^.*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 100, pattern: "^.*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, minLength: 3, maxLength: 6, pattern: "^[A-Z]*$", enum: "GET", "POST", "PUT", "DELETE", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```
