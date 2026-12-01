# vault_payment_tokens.definitions-link_description_list

An array of request-related [HATEOAS links](/api/rest/responses/#hateoas-links)
that are either relevant to the issue by providing additional information or
offering potential resolutions.

```jsonc
[
  {
    "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
    "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
    "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
  }
]
```
