# patch_request

An array of JSON patch objects to apply partial updates to resources.

```jsonc
[
  {
    "op": "add",  // string, required, enum: "add", "remove", "replace", "move", "copy", "test", The operation.
    "path": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location at which to complete the operation.
    "value": null,  // any, optional, The value to apply. The <code>remove</code>, <code>copy</code>, and <code>move</code> operations do not require a value. Since <a href="https://www.rfc-editor.org/rfc/rfc6902">JSON Patch</a> allows any type for <code>value</code>, the <code>type</code> property is not specified.
    "from": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location from which to move the value. Required for the <code>move</code> operation.
  }
]
```
