# reporting_transactions.email_address

The internationalized email address.**Note:** Up to 64 characters are allowed
before and 255 characters are allowed after the `@` sign. However, the generally
accepted maximum length for an email address is 254 characters. The pattern
verifies that an unquoted `@` sign exists.

```jsonc
"string"  // string, format: ppaas_common_email_address_v2, minLength: 3, maxLength: 254, pattern: "^.+@[^"\-].+$", The internationalized email address.<blockquote><strong>Note:</strong> Up to 64 characters are allowed before and 255 characters are allowed after the <code>@</code> sign. However, the generally accepted maximum length for an email address is 254 characters. The pattern verifies that an unquoted <code>@</code> sign exists.</blockquote>
```
