# payments_payment.link_description

The request-related [HATEOAS link](/api/rest/responses/#hateoas-links)
information.

```jsonc
{
  "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
  "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
  "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
  "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
  "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
  "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
  "schema": {
    "additionalItems": null,  // object, optional, Any additional items.
    "dependencies": null,  // object, optional, The dependencies.
    "items": null,  // object, optional, An item.
    "definitions": null,  // object, optional, Definitions.
    "patternProperties": null,  // object, optional, The pattern properties.
    "properties": null,  // object, optional, The properties.
    "allOf": [  // array of object, optional
      null
    ],
    "anyOf": [  // array of object, optional
      null
    ],
    "oneOf": [  // array of object, optional
      null
    ],
    "not": null,  // object, optional, Not.
    "links": [  // array of object, optional
      null
    ],
    "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
    "media": {
      "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
      "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
    },
    "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
  },
  "targetSchema": {
    "additionalItems": null,  // object, optional, Any additional items.
    "dependencies": null,  // object, optional, The dependencies.
    "items": null,  // object, optional, An item.
    "definitions": null,  // object, optional, Definitions.
    "patternProperties": null,  // object, optional, The pattern properties.
    "properties": null,  // object, optional, The properties.
    "allOf": [  // array of object, optional
      null
    ],
    "anyOf": [  // array of object, optional
      null
    ],
    "oneOf": [  // array of object, optional
      null
    ],
    "not": null,  // object, optional, Not.
    "links": [  // array of object, optional
      null
    ],
    "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
    "media": {
      "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
      "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
    },
    "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
  }
}
```
