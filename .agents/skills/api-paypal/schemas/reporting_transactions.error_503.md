# reporting_transactions.error_503

The server is temporarily unable to handle the request, for example, because of
planned maintenance or downtime.

```jsonc
{
  "name": "SERVICE_UNAVAILABLE",  // string, optional, enum: "SERVICE_UNAVAILABLE"
  "message": "Service Unavailable.",  // string, optional, enum: "Service Unavailable."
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
