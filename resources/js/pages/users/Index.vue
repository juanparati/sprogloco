<script setup lang="ts">
import { Head, router, usePage } from '@inertiajs/vue3';
import { Pencil, Plus, Trash2 } from '@lucide/vue';
import { computed, ref } from 'vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import Heading from '@/components/Heading.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import UserFormDialog from '@/components/UserFormDialog.vue';
import { destroy, index } from '@/routes/users';
import type { ManagedUser, SelectOption } from '@/types';

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Users',
                href: index(),
            },
        ],
    },
});

const props = defineProps<{
    users: ManagedUser[];
    explanationLanguages: SelectOption[];
}>();

const page = usePage();
const currentUserId = computed(() => page.props.auth.user.id);

const isFormOpen = ref(false);
const editingUser = ref<ManagedUser | null>(null);

const userToDelete = ref<ManagedUser | null>(null);
const isDeleteOpen = ref(false);
const isDeleting = ref(false);

function languageLabel(value: string): string {
    return (
        props.explanationLanguages.find((language) => language.value === value)
            ?.label ?? value
    );
}

function openCreate() {
    editingUser.value = null;
    isFormOpen.value = true;
}

function openEdit(user: ManagedUser) {
    editingUser.value = user;
    isFormOpen.value = true;
}

function confirmDelete(user: ManagedUser) {
    userToDelete.value = user;
    isDeleteOpen.value = true;
}

function deleteUser() {
    if (!userToDelete.value) {
        return;
    }

    router.visit(destroy(userToDelete.value.id), {
        preserveScroll: true,
        onStart: () => (isDeleting.value = true),
        onFinish: () => (isDeleting.value = false),
        onSuccess: () => (isDeleteOpen.value = false),
    });
}
</script>

<template>
    <Head title="Users" />

    <div class="flex flex-col gap-6 p-4">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <Heading
                title="Users"
                description="Create accounts and share the password privately"
            />
            <Button @click="openCreate">
                <Plus />
                New user
            </Button>
        </div>

        <div class="overflow-hidden rounded-xl border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>Name</TableHead>
                        <TableHead>Email</TableHead>
                        <TableHead class="hidden md:table-cell">
                            Explanation language
                        </TableHead>
                        <TableHead class="hidden md:table-cell">
                            Created
                        </TableHead>
                        <TableHead class="w-0">
                            <span class="sr-only">Actions</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow v-for="user in users" :key="user.id">
                        <TableCell class="font-medium">
                            <div class="flex items-center gap-2">
                                {{ user.name }}
                                <Badge v-if="user.is_admin" variant="secondary">
                                    Admin
                                </Badge>
                            </div>
                        </TableCell>
                        <TableCell>{{ user.email }}</TableCell>
                        <TableCell class="hidden md:table-cell">
                            {{ languageLabel(user.explanation_language) }}
                        </TableCell>
                        <TableCell class="hidden md:table-cell">
                            {{ new Date(user.created_at).toLocaleDateString() }}
                        </TableCell>
                        <TableCell>
                            <div class="flex justify-end gap-1">
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    @click="openEdit(user)"
                                >
                                    <Pencil />
                                    <span class="sr-only">Edit</span>
                                </Button>
                                <Button
                                    v-if="user.id !== currentUserId"
                                    variant="ghost"
                                    size="icon"
                                    @click="confirmDelete(user)"
                                >
                                    <Trash2 />
                                    <span class="sr-only">Delete</span>
                                </Button>
                            </div>
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>

        <UserFormDialog
            v-model:open="isFormOpen"
            :user="editingUser"
            :is-current-user="editingUser?.id === currentUserId"
            :explanation-languages="explanationLanguages"
        />

        <ConfirmDialog
            v-model:open="isDeleteOpen"
            :title="`Delete ${userToDelete?.name ?? 'user'}?`"
            description="This also deletes all their texts and Common Mistakes data. It can't be undone."
            confirm-label="Delete user"
            :processing="isDeleting"
            @confirm="deleteUser"
        />
    </div>
</template>
