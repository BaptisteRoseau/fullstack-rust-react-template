# billingAddress

The customer's billing address details. We advise to provide these details to
improve fraud protection and conversion.

Should include `email` or a valid postal address consisting of
`streetAndNumber`, `postalCode`, `city` and `country`.

Required for payment method `alma`, `in3`, `klarna`, `billie`, `billink` and
`riverty`.

```jsonc
{
  "title": "Mr.",  // string, optional, The title of the person, for example *Mr.* or *Mrs.*.
  "givenName": "Piet",  // string, optional, The given name (first name) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
  "familyName": "Mondriaan",  // string, optional, The given family name (surname) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
  "organizationName": "Mollie B.V.",  // string, optional, The name of the organization, in case the addressee is an organization.
  "streetAndNumber": "Keizersgracht 126",  // string, optional, A street and street number.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
  "streetAdditional": "Apt. 1",  // string, optional, Any additional addressing details, for example an apartment number.
  "postalCode": "1234AB",  // string, optional, A postal code. This field may be required if the provided country has a postal code system.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
  "email": "piet@example.org",  // string, optional, A valid e-mail address.  If you provide the email address for a `banktransfer` payment, we will automatically send the instructions email upon payment creation. The language of the email will follow the locale parameter of the payment.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.  If the domain contains non-ASCII characters, encode it as Punycode per [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492).
  "phone": 31208202070,  // string, optional, If provided, it must be in the [E.164](https://en.wikipedia.org/wiki/E.164) format. For example: +31208202070.
  "city": "Amsterdam",  // string, optional, A city name.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
  "region": "Noord-Holland",  // string, optional, The top-level administrative subdivision of the country. For example: Noord-Holland.
  "country": "NL"  // string, optional, A country code in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
}
```
