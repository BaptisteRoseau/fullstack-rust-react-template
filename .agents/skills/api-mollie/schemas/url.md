# url

In v2 endpoints, URLs are commonly represented as objects with an `href` and
`type` field.

```jsonc
{
  "href": "https://...",  // string, required, The actual URL string.
  "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
}
```
