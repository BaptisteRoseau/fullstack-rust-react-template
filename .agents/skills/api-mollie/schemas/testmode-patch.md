# testmode-patch

Whether the entity was created in test mode or live mode. This field does not
update the mode of the entity.

Most API credentials are specifically created for either live mode or test mode,
in which case this parameter must not be sent. For organization-level
credentials such as OAuth access tokens, you can enable test mode by setting
`testmode` to `true`.

```jsonc
false  // boolean, Whether the entity was created in test mode or live mode. This field does not update the mode of the entity.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
```
