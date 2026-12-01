---
name: api-mollie
description: The API documentation and specifications of Mollie API
allowed-tools:
  - Read
  - Bash(ls *)
  - Bash(grep *)
  - Bash(find *)
---

# Mollie API Documentation

**Version:** 1.0.0 | **License:** Attribution-NonCommercial-ShareAlike 4.0
International

**Source:** the official Mollie OpenAPI specification,
<https://github.com/mollie/openapi-specs>, trimmed to the endpoints a payment backend uses.

**Servers:**

- <https://api.mollie.com>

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
