# reporting_transactions.store_info

The store information.

```jsonc
{
  "store_id": "string",  // string, optional, minLength: 1, maxLength: 100, pattern: "^[a-zA-Z0-9]*$", The ID of a store for a merchant in the system of record.
  "terminal_id": "string"  // string, optional, minLength: 1, maxLength: 60, pattern: "^[a-zA-Z0-9]*$", The terminal ID for the checkout stand in a merchant store.
}
```
