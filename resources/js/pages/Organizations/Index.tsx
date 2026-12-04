import { Form, Head, Link } from '@inertiajs/react';
import { ArrowRight, Building2 } from 'lucide-react';

import { FlashToasts } from '@/components/flash-toasts';
import { FormField } from '@/components/form-field';
import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import type { OrganizationsIndexProps } from '@/lib/interfaces/pages';
import { accountRoutes, routes } from '@/lib/services/routes';

export default function Index({ memberships }: OrganizationsIndexProps) {
    return (
        <div className="flex min-h-svh items-center justify-center bg-muted p-6">
            <Head title="Organizations" />
            <div className="flex w-full max-w-lg flex-col gap-6">
                <Card>
                    <CardHeader>
                        <CardTitle>Your organizations</CardTitle>
                        <CardDescription>
                            {memberships.length
                                ? 'Pick one to work in. Your role decides what you can change.'
                                : 'You are not in any organization yet. Create one, or ask an admin to add you.'}
                        </CardDescription>
                    </CardHeader>
                    {memberships.length > 0 && (
                        <CardContent className="flex flex-col gap-2">
                            {memberships.map((membership) => (
                                <Link
                                    key={membership.id}
                                    href={routes(membership.slug).dashboard}
                                    className="group flex items-center gap-3 rounded-lg border p-3 transition hover:bg-accent"
                                >
                                    <div className="flex size-9 items-center justify-center rounded-md bg-primary text-primary-foreground">
                                        <Building2 className="size-4" />
                                    </div>
                                    <span className="flex-1 font-medium">{membership.name}</span>
                                    <StatusBadge status={membership.role} />
                                    <ArrowRight className="size-4 text-muted-foreground transition group-hover:translate-x-0.5" />
                                </Link>
                            ))}
                        </CardContent>
                    )}
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>New organization</CardTitle>
                        <CardDescription>You will be its owner.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form action={accountRoutes.organizations} method="post" className="flex items-start gap-3">
                            {({ errors, processing }) => (
                                <>
                                    <div className="flex-1">
                                        <FormField
                                            label="Name"
                                            name="name"
                                            placeholder="Acme Inc."
                                            required
                                            error={errors.name}
                                        />
                                    </div>
                                    <Button type="submit" disabled={processing} className="mt-7">
                                        Create
                                    </Button>
                                </>
                            )}
                        </Form>
                    </CardContent>
                </Card>

                <Link
                    href={accountRoutes.logout}
                    method="post"
                    as="button"
                    className="text-sm text-muted-foreground hover:text-foreground"
                >
                    Log out
                </Link>
            </div>
            <FlashToasts />
        </div>
    );
}
