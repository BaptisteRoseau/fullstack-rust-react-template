# list-links

Links to help navigate through the lists of items. Every URL object will contain
an `href` and a `type` field.

```jsonc
{
  "self": {
    "href": "https://...",  // string, required, The actual URL string.
    "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
  },
  "previous": {
    "href": "https://...",  // string, optional, The actual URL string.
    "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
  },
  "next": {
    "href": "https://...",  // string, optional, The actual URL string.
    "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
  },
  "documentation": {
    "href": "https://...",  // string, required, The actual URL string.
    "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
  }
}
```
