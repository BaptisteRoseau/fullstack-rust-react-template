# billing_subscriptions.application_context

The application context, which customizes the payer experience during the
subscription approval process with PayPal.

```jsonc
{
  "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site.
  "locale": "string",  // string, format: ppaas_common_language_v3, optional, minLength: 2, maxLength: 10, pattern: "^[a-z]{2}(?:-[A-Z][a-z]{3})?(?:-(?:[A-Z]{2}|[0-9]{3}))?$", The [language tag](https://tools.ietf.org/html/bcp47#section-2) for the language in which to localize the error-related strings, such as messages, issues, and suggested actions. The tag is made up of the [ISO 639-2 language code](https://www.loc.gov/standards/iso639-2/php/code_list.php), the optional [ISO-15924 script tag](https://www.unicode.org/iso15924/codelists.html), and the [ISO-3166 alpha-2 country code](/api/rest/reference/country-codes/) or [M49 region code](https://unstats.un.org/unsd/methodology/m49/).
  "shipping_preference": "GET_FROM_FILE",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
  "user_action": "CONTINUE",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "CONTINUE", "SUBSCRIBE_NOW", Configures the label name to `Continue` or `Subscribe Now` for subscription consent experience.
  "payment_method": {
    "payee_preferred": "UNRESTRICTED"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "UNRESTRICTED", "IMMEDIATE_PAYMENT_REQUIRED", The merchant-preferred payment methods.
  },
  "return_url": "string",  // string, format: uri, required, minLength: 10, maxLength: 4000, The URL where the customer is redirected after the customer approves the payment.
  "cancel_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 4000, The URL where the customer is redirected after the customer cancels the payment.
}
```
