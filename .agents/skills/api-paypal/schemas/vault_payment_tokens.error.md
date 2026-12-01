# vault_payment_tokens.error

The error details.

```jsonc
{
  "name": "string",  // string, required, The human-readable, unique name of the error.
  "message": "string",  // string, required, The message that describes the error.
  "debug_id": "string",  // string, required, The PayPal internal ID. Used for correlation purposes.
  "details": [  // array of vault_payment_tokens.error_details-2, optional
    {
      "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, The value of the field that caused the error.
      "location": "body",  // string, optional, The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, The unique, fine-grained application-level error code.
      "links": [  // array of vault_payment_tokens.link_description, optional
        {
          "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
          "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
          "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
        }
      ],
      "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "links": [  // array of vault_payment_tokens.link_description, optional
    {
      "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```
