import { apiCall, sdk } from '@/api/client'

import {
    fromCreateApiKeyResponse,
    fromApiKeyMetadata,
    toCreateApiKeyRequest,
} from './converters'
import type { ApiKey, CreatedApiKey, NewApiKey } from './types'

export async function fetchApiKeys(): Promise<ApiKey[]> {
    const response = await apiCall(() => sdk.listApiKeys())
    return response.map(fromApiKeyMetadata)
}

export async function fetchApiKey(apiKeyId: string): Promise<ApiKey> {
    return fromApiKeyMetadata(
        await apiCall(() => sdk.getApiKey({ path: { id: apiKeyId } })),
    )
}

export async function createApiKey(apiKey: NewApiKey): Promise<CreatedApiKey> {
    return fromCreateApiKeyResponse(
        await apiCall(() =>
            sdk.createApiKey({ body: toCreateApiKeyRequest(apiKey) }),
        ),
    )
}

export async function revokeApiKey(apiKeyId: string): Promise<void> {
    await apiCall(() => sdk.deleteApiKey({ path: { id: apiKeyId } }))
}
