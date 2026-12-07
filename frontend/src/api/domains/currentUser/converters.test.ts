import { fromGetMeResponse, toPatchMeRequest } from './converters'

const wireCurrentUser = {
    id: 'user-1',
    username: 'ada',
    email: 'ada@example.com',
    firstName: 'Ada',
    lastName: 'Lovelace',
    permissions: ['UploadFile'],
    createdAt: Date.UTC(2026, 0, 15),
    updatedAt: Date.UTC(2026, 1, 20),
}

it('reads createdAt as milliseconds, not seconds', () => {
    const user = fromGetMeResponse(wireCurrentUser)

    expect(
        user.createdAt.toISOString(),
        `expected 2026-01-15, got ${user.createdAt.toISOString()}`,
    ).toBe('2026-01-15T00:00:00.000Z')
    expect(
        user.updatedAt.toISOString(),
        `expected 2026-02-20, got ${user.updatedAt.toISOString()}`,
    ).toBe('2026-02-20T00:00:00.000Z')
})

it('carries the identity fields across unchanged', () => {
    const user = fromGetMeResponse(wireCurrentUser)

    expect(user.email, `expected the email, got ${user.email}`).toBe(
        'ada@example.com',
    )
    expect(user.username, `expected the username, got ${user.username}`).toBe(
        'ada',
    )
    expect(
        user.permissions,
        `expected the permissions, got ${user.permissions.join(', ')}`,
    ).toEqual(['UploadFile'])
})

it('sends only the fields the user owns', () => {
    const request = toPatchMeRequest({
        firstName: 'Augusta',
        lastName: 'King',
    })

    expect(
        request,
        `the request must not carry read-only fields: ${JSON.stringify(request)}`,
    ).toEqual({ firstName: 'Augusta', lastName: 'King' })
})
