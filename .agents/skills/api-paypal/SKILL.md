---
name: api-paypal
description: The API documentation and specifications of PayPal REST API
allowed-tools:
  - Read
  - Bash(ls *)
  - Bash(grep *)
  - Bash(find *)
---

# PayPal REST API Documentation

**Version:** 2.32

**Source:** the official PayPal OpenAPI specification,
<https://github.com/paypal/paypal-rest-api-specifications>, trimmed to the endpoints a payment backend uses.

**Servers:**

- <https://api-m.paypal.com> — Server for https scheme.

## API Description

An order represents a payment between two or more parties. Use the Orders API to
create, update, retrieve, authorize, and capture orders.

## Navigation

Given your goal, read the relevant index.md file links bellow and subsequent
file to the endpoints required to achieve your task. Avoid using `ls` and
`grep`, use them only when after the indexes if they did not provide the
information required, or if you have to search for a specific pattern. Only
follow markdown links references required to achieve your goal. The less files
you read, the better.

Read the following files depending on your current needs:

- [authentication/index.md](./authentication/index.md): Authentication workflows
- [endpoints/index.md](./endpoints/index.md): API endpoints
- [schemas/index.md](./schemas/index.md): Data schemas, only if you need them
  alone. They are already included in endpoints.

## OpenAPI Manifest

The raw OpenAPI manifest is available at [`openapi.json`](./openapi.json). It is
provided only for tools that require the raw spec — e.g. generating an SDK, a
Swagger/OpenAPI client, or a fuzzer. Do **not** read it to navigate this API:
the indexed markdown files above contain the same information organized for far
fewer tokens.
