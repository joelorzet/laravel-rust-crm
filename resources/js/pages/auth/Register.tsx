import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout';

export default function Register() {
    return (
        <AuthLayout
            title="Create your account"
            description="Then create or join an organization"
            footer={
                <>
                    Already registered?{' '}
                    <Link href="/login" className="font-medium text-foreground underline underline-offset-4">
                        Log in
                    </Link>
                </>
            }
        >
            <Form action="/register" method="post" resetOnError={['password', 'password_confirmation']}>
                {({ errors, processing }) => (
                    <FieldGroup>
                        <FormField
                            label="Name"
                            name="name"
                            autoComplete="name"
                            autoFocus
                            required
                            error={errors.name}
                        />
                        <FormField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <FormField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                            description="At least 8 characters."
                        />
                        <FormField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing} className="w-full">
                            Create account
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AuthLayout>
    );
}
