export type CurrentUser = {
    id: string
    username: string
    email: string
    firstName: string
    lastName: string
    permissions: string[]
    createdAt: Date
    updatedAt: Date
}

export type ProfileUpdate = Pick<CurrentUser, 'firstName' | 'lastName'>
