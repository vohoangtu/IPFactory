<?php

namespace Database\Factories;

use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Str;

/**
 * @extends \Illuminate\Database\Eloquent\Factories\Factory<\App\Modules\WorldOS\Models\User>
 */
class UserFactory extends Factory
{
    /**
     * The model this factory builds.
     *
     * Laravel's default resolution maps Database\\Factories\\UserFactory to
     * App\\User, which does not exist here — the model lives in a module
     * namespace. Without this the factory throws and every Feature test that
     * needs an authenticated user fails.
     *
     * @var class-string<\App\Modules\WorldOS\Models\User>
     */
    protected $model = \App\Modules\WorldOS\Models\User::class;

    /**
     * The current password being used by the factory.
     */
    protected static ?string $password;

    /**
     * Define the model's default state.
     *
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'name' => fake()->name(),
            'email' => fake()->unique()->safeEmail(),
            'email_verified_at' => now(),
            'password' => static::$password ??= Hash::make('password'),
            'remember_token' => Str::random(10),
        ];
    }

    /**
     * Indicate that the model's email address should be unverified.
     */
    public function unverified(): static
    {
        return $this->state(fn (array $attributes) => [
            'email_verified_at' => null,
        ]);
    }
}
