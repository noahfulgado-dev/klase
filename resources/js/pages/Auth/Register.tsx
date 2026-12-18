import { Head, Link, useForm } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import type { FormEvent } from 'react';

import { AuthLayout } from '../../components/auth/AuthLayout';
import { TextField } from '../../components/auth/TextField';

export default function Register() {
    const { data, setData, post, processing, errors, reset } = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        post('/register', {
            onFinish: () => reset('password', 'password_confirmation'),
        });
    }

    return (
        <>
            <Head title="Create an account - Klase" />

            <AuthLayout
                title="Create your account."
                description="Set up your workspace and keep every class record in one place."
                footer={
                    <>
                        Already have an account?{' '}
                        <Link href="/login" className="font-medium text-accent underline-offset-4 hover:underline">
                            Sign in
                        </Link>
                    </>
                }
            >
                <form onSubmit={submit} noValidate className="space-y-5">
                    <TextField
                        label="Full name"
                        name="name"
                        type="text"
                        autoComplete="name"
                        autoFocus
                        required
                        placeholder="Rosa Torres"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        error={errors.name}
                    />
                    <TextField
                        label="Email address"
                        name="email"
                        type="email"
                        autoComplete="email"
                        required
                        placeholder="you@school.edu.ph"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        error={errors.email}
                    />
                    <TextField
                        label="Password"
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        required
                        placeholder="At least 8 characters"
                        hint="Use at least 8 characters."
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        error={errors.password}
                    />
                    <TextField
                        label="Confirm password"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        required
                        placeholder="Repeat your password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                        error={errors.password_confirmation}
                    />

                    <button
                        type="submit"
                        disabled={processing}
                        className="inline-flex h-11 w-full items-center justify-center gap-2 rounded-[6px] bg-accent px-5 text-[14px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c] focus-visible:outline-accent disabled:cursor-not-allowed disabled:opacity-70"
                    >
                        {processing ? 'Creating account…' : 'Create account'}
                        {!processing ? <ArrowRight className="size-4" strokeWidth={1.75} /> : null}
                    </button>
                </form>

                <p className="mt-6 text-[12px] leading-relaxed text-muted">
                    Your workspace starts empty. Classes, students, and grades you add will appear on your dashboard.
                </p>
            </AuthLayout>
        </>
    );
}
