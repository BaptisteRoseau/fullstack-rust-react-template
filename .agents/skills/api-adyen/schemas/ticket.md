# Ticket

```jsonc
{
  "issueAddress": "string",  // string, optional, The address of the organization that issued the ticket. \* minLength: 0 characters \* maxLength: 16 characters \* **additionalData key:** `airline.ticket_issue_address`
  "issueDate": "string",  // string, format: date, optional, The date that the ticket was issued to the passenger. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `airline.issue_date`
  "number": "string"  // string, optional, The ticket's unique identifier. \* minLength: 1 character \* maxLength: 15 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.ticket_number`
}
```
