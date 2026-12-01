# reporting_transactions.country_code

The [two-character ISO 3166-1
code](/docs/integration/direct/rest/country-codes/) that identifies the country
or region.**Note:** The country code for Great Britain is `GB` and not `UK` as
used in the top-level domain names for that country. Use the `C2` country code
for China worldwide for comparable uncontrolled price (CUP) method, bank card,
and cross-border transactions.

```jsonc
"string"  // string, format: ppaas_common_country_code_v2, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/docs/integration/direct/rest/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
```
