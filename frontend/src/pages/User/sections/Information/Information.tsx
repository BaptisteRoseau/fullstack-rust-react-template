import { Trans, useLingui } from '@lingui/react/macro'
import * as z from 'zod'

import { useApiErrorMessage } from '@/api/errors'
import { useApiCurrentUser } from '@/api/hooks/useApiCurrentUser'
import { useApiUpdateCurrentUser } from '@/api/hooks/useApiUpdateCurrentUser'
import { TextField } from '@/components/forms/fields/TextField'
import { Form } from '@/components/forms/Form'
import { Badge } from '@/design-system/Badge'
import { Button } from '@/design-system/Button'
import { Card } from '@/design-system/Card'
import { Spinner } from '@/design-system/Spinner'
import { ContentLayout } from '@/layouts/ContentLayout'
import { useNotifications } from '@/stores/notifications'
import { formatDateTime } from '@/utils/date'

import styles from './information.module.scss'

const profileSchema = z.object({
    firstName: z.string().min(1),
    lastName: z.string().min(1),
})

export function Information() {
    const { t } = useLingui()
    const { data: user, isLoading } = useApiCurrentUser()
    const { trigger, isMutating } = useApiUpdateCurrentUser()
    const apiErrorMessage = useApiErrorMessage()
    const addNotification = useNotifications((state) => state.addNotification)

    if (isLoading) {
        return <Spinner size="lg" label={t`Loading`} />
    }

    if (!user) {
        return null
    }

    async function handleSubmit(values: z.infer<typeof profileSchema>) {
        try {
            await trigger(values)
            addNotification({
                type: 'success',
                title: t`Profile updated`,
            })
        } catch (error) {
            addNotification({
                type: 'error',
                title: t`Could not update the profile`,
                message: apiErrorMessage(error),
            })
        }
    }

    return (
        <ContentLayout
            title={t`Information`}
            description={t`The profile shared with the rest of the application.`}
        >
            <Card>
                <dl className={styles.facts}>
                    <div className={styles.fact}>
                        <dt>
                            <Trans>Email</Trans>
                        </dt>
                        <dd>{user.email}</dd>
                    </div>
                    <div className={styles.fact}>
                        <dt>
                            <Trans>Permissions</Trans>
                        </dt>
                        <dd className={styles.permissions}>
                            {user.permissions.length === 0
                                ? '—'
                                : user.permissions.map((permission) => (
                                      <Badge key={permission}>
                                          {permission}
                                      </Badge>
                                  ))}
                        </dd>
                    </div>
                    <div className={styles.fact}>
                        <dt>
                            <Trans>Member since</Trans>
                        </dt>
                        <dd>{formatDateTime(user.createdAt)}</dd>
                    </div>
                </dl>
            </Card>

            <Card>
                <Form
                    schema={profileSchema}
                    onSubmit={handleSubmit}
                    className={styles.form}
                    defaultValues={{
                        firstName: user.firstName,
                        lastName: user.lastName,
                    }}
                >
                    {() => (
                        <>
                            <TextField name="firstName" label={t`First name`} />
                            <TextField name="lastName" label={t`Last name`} />
                            <div className={styles.actions}>
                                <Button type="submit" disabled={isMutating}>
                                    <Trans>Save changes</Trans>
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </ContentLayout>
    )
}
