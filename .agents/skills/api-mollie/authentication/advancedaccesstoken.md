# advancedAccessToken

Authenticates API requests with configurable permissions. Can access
organization-level resources and optionally scope to a specific payment profile
(`access_...`). Use for advanced integrations — such as bookkeeping or reporting
tools — that need fine-grained control over API access.

Tokens are shown only once, at creation. Store it securely — it cannot be
retrieved afterwards. If lost, create a new token under Developers → API access
tokens in the Dashboard and revoke the old one.

HTTP `bearer` authentication.

The api key, token or basic auth is stored under the environment variable
$MOLLIE_API_KEY. You are not allowed to read the content of that variable, you
must call it as $MOLLIE_API_KEY If the following commands shows the token is not
set, ask the user to provide it:

```bash
[ -n "${MOLLIE_API_KEY:+x}" ] && echo set || echo "unset or empty"
```

```http
GET /example HTTP/1.1
Authorization: Bearer $MOLLIE_API_KEY
```
