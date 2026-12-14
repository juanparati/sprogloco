<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { watch } from 'vue';
import InputError from '@/components/InputError.vue';
import PasswordInput from '@/components/PasswordInput.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { store, update } from '@/routes/users';
import type { ManagedUser, SelectOption } from '@/types';

type Props = {
    user: ManagedUser | null;
    isCurrentUser: boolean;
    explanationLanguages: SelectOption[];
};

const props = defineProps<Props>();

const open = defineModel<boolean>('open', { required: true });

const form = useForm({
    name: '',
    email: '',
    password: '',
    is_admin: false,
    explanation_language: 'en',
});

watch(open, (isOpen) => {
    if (!isOpen) {
        return;
    }

    form.defaults({
        name: props.user?.name ?? '',
        email: props.user?.email ?? '',
        password: '',
        is_admin: props.user?.is_admin ?? false,
        explanation_language: props.user?.explanation_language ?? 'en',
    });
    form.reset();
    form.clearErrors();
});

function submit() {
    form.submit(props.user ? update(props.user.id) : store(), {
        preserveScroll: true,
        onSuccess: () => {
            open.value = false;
        },
    });
}
</script>

<template>
    <Dialog v-model:open="open">
        <DialogContent>
            <form class="space-y-6" @submit.prevent="submit">
                <DialogHeader>
                    <DialogTitle>
                        {{ user ? 'Edit user' : 'New user' }}
                    </DialogTitle>
                    <DialogDescription>
                        {{
                            user
                                ? 'Leave the password blank to keep the current one.'
                                : 'Share the password with the new user privately.'
                        }}
                    </DialogDescription>
                </DialogHeader>

                <div class="grid gap-2">
                    <Label for="user-name">Name</Label>
                    <Input
                        id="user-name"
                        v-model="form.name"
                        required
                        autocomplete="off"
                    />
                    <InputError :message="form.errors.name" />
                </div>

                <div class="grid gap-2">
                    <Label for="user-email">Email address</Label>
                    <Input
                        id="user-email"
                        v-model="form.email"
                        type="email"
                        required
                        autocomplete="off"
                    />
                    <InputError :message="form.errors.email" />
                </div>

                <div class="grid gap-2">
                    <Label for="user-password">Password</Label>
                    <PasswordInput
                        id="user-password"
                        v-model="form.password"
                        :required="!user"
                        autocomplete="new-password"
                    />
                    <InputError :message="form.errors.password" />
                </div>

                <div class="grid gap-2">
                    <Label for="user-explanation-language">
                        Explanation language
                    </Label>
                    <Select
                        :model-value="form.explanation_language"
                        @update:model-value="
                            (value) =>
                                (form.explanation_language = String(value))
                        "
                    >
                        <SelectTrigger
                            id="user-explanation-language"
                            class="w-full"
                        >
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem
                                v-for="language in explanationLanguages"
                                :key="language.value"
                                :value="language.value"
                            >
                                {{ language.label }}
                            </SelectItem>
                        </SelectContent>
                    </Select>
                    <InputError :message="form.errors.explanation_language" />
                </div>

                <div class="grid gap-2">
                    <Label for="user-is-admin" class="flex items-center gap-3">
                        <Checkbox
                            id="user-is-admin"
                            :model-value="form.is_admin"
                            :disabled="isCurrentUser"
                            @update:model-value="
                                (value) => (form.is_admin = value === true)
                            "
                        />
                        <span>Admin</span>
                    </Label>
                    <p
                        v-if="isCurrentUser"
                        class="text-sm text-muted-foreground"
                    >
                        You can't remove your own admin rights.
                    </p>
                    <InputError :message="form.errors.is_admin" />
                </div>

                <DialogFooter class="gap-2">
                    <DialogClose as-child>
                        <Button type="button" variant="secondary">
                            Cancel
                        </Button>
                    </DialogClose>
                    <Button type="submit" :disabled="form.processing">
                        <Spinner v-if="form.processing" />
                        {{ user ? 'Save' : 'Create user' }}
                    </Button>
                </DialogFooter>
            </form>
        </DialogContent>
    </Dialog>
</template>
