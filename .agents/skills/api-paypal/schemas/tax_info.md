# tax_info

The tax ID of the customer. The customer is also known as the payer. Both
`tax_id` and `tax_id_type` are required.

```jsonc
{
  "tax_id": "string",  // string, required, minLength: 1, maxLength: 14, pattern: "^.*([a-zA-Z0-9]).*$", The customer's tax ID value.
  "tax_id_type": "BR_CPF"  // string, required, enum: "BR_CPF", "BR_CNPJ", The customer's tax ID type.
}
```
