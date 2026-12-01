# payments_payment.link_schema

The request data or link target.

```jsonc
{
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
```
