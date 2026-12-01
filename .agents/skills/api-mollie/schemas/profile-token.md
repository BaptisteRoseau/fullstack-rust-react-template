# profileToken

The identifier referring to the [profile](get-profile) this entity belongs to.

Most API credentials are linked to a single profile. In these cases the
`profileId` can be omitted in the creation request. For organization-level
credentials such as OAuth access tokens however, the `profileId` parameter is
required.

```jsonc
"pfl_5B8cwPMGnU"  // string, pattern: "^pfl_.+$", The identifier referring to the [profile](get-profile) this entity belongs to.  Most API credentials are linked to a single profile. In these cases the `profileId` can be omitted in the creation request. For organization-level credentials such as OAuth access tokens however, the `profileId` parameter is required.
```
