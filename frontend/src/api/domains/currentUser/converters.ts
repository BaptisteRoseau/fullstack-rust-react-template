import type { GetMeResponse, PatchMeRequest } from '@/api/generated'

import type { CurrentUser, ProfileUpdate } from './types'

/** `createdAt` and `updatedAt` are Unix timestamps in milliseconds on this endpoint. */
export function fromGetMeResponse(response: GetMeResponse): CurrentUser {
    return {
        id: response.id,
        username: response.username,
        email: response.email,
        firstName: response.firstName,
        lastName: response.lastName,
        permissions: response.permissions,
        createdAt: new Date(response.createdAt),
        updatedAt: new Date(response.updatedAt),
    }
}

export function toPatchMeRequest(profile: ProfileUpdate): PatchMeRequest {
    return { firstName: profile.firstName, lastName: profile.lastName }
}
