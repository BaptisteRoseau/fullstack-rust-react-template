# testmode-create

Whether to create the entity in test mode or live mode.

Most API credentials are specifically created for either live mode or test mode,
in which case this parameter must not be sent. For organization-level
credentials such as OAuth access tokens, you can enable test mode by setting
`testmode` to `true`.

```jsonc
false  // array[boolean, null], Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
```
