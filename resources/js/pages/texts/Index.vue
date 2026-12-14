<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { ChevronLeft, ChevronRight, FileText, Plus, Trash2 } from '@lucide/vue';
import { ref } from 'vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import Heading from '@/components/Heading.vue';
import { Button } from '@/components/ui/button';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import { create, destroy, index, show } from '@/routes/texts';
import type { Paginated, TextListItem } from '@/types';

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Texts',
                href: index(),
            },
        ],
    },
});

defineProps<{
    texts: Paginated<TextListItem>;
}>();

const textToDelete = ref<TextListItem | null>(null);
const isDeleteOpen = ref(false);
const isDeleting = ref(false);

function confirmDelete(text: TextListItem) {
    textToDelete.value = text;
    isDeleteOpen.value = true;
}

function deleteText() {
    if (!textToDelete.value) {
        return;
    }

    router.visit(destroy(textToDelete.value.id), {
        preserveScroll: true,
        onStart: () => (isDeleting.value = true),
        onFinish: () => (isDeleting.value = false),
        onSuccess: () => (isDeleteOpen.value = false),
    });
}
</script>

<template>
    <Head title="Texts" />

    <div class="flex flex-col gap-6 p-4">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <Heading
                title="Texts"
                description="Write in Danish and put the words you don't know in {braces}"
            />
            <Button as-child>
                <Link :href="create()">
                    <Plus />
                    New text
                </Link>
            </Button>
        </div>

        <div
            v-if="texts.data.length === 0"
            class="flex flex-col items-center gap-4 rounded-xl border border-dashed p-10 text-center"
        >
            <FileText class="size-8 text-muted-foreground" />
            <div class="space-y-1">
                <p class="font-medium">No texts yet</p>
                <p class="text-sm text-muted-foreground">
                    Write your first text and SprogLoco will correct it.
                </p>
            </div>
            <Button as-child>
                <Link :href="create()">Write a text</Link>
            </Button>
        </div>

        <template v-else>
            <div class="overflow-hidden rounded-xl border">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Title</TableHead>
                            <TableHead class="hidden sm:table-cell">
                                Helper language
                            </TableHead>
                            <TableHead class="hidden sm:table-cell">
                                Updated
                            </TableHead>
                            <TableHead class="w-0">
                                <span class="sr-only">Actions</span>
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <TableRow v-for="text in texts.data" :key="text.id">
                            <TableCell
                                class="max-w-0 truncate font-medium sm:max-w-md"
                            >
                                <Link
                                    :href="show(text.id)"
                                    class="hover:underline"
                                >
                                    {{ text.title }}
                                </Link>
                            </TableCell>
                            <TableCell class="hidden sm:table-cell">
                                {{ text.helper_language }}
                            </TableCell>
                            <TableCell class="hidden sm:table-cell">
                                {{
                                    new Date(
                                        text.updated_at,
                                    ).toLocaleDateString()
                                }}
                            </TableCell>
                            <TableCell>
                                <div class="flex justify-end">
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        @click="confirmDelete(text)"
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

            <div
                v-if="texts.last_page > 1"
                class="flex items-center justify-between gap-4"
            >
                <p class="text-sm text-muted-foreground">
                    Page {{ texts.current_page }} of {{ texts.last_page }}
                </p>
                <div class="flex gap-2">
                    <Button
                        variant="outline"
                        size="sm"
                        :disabled="!texts.prev_page_url"
                        as-child
                    >
                        <Link
                            :href="texts.prev_page_url ?? ''"
                            :class="{
                                'pointer-events-none opacity-50':
                                    !texts.prev_page_url,
                            }"
                            preserve-scroll
                        >
                            <ChevronLeft />
                            Previous
                        </Link>
                    </Button>
                    <Button
                        variant="outline"
                        size="sm"
                        :disabled="!texts.next_page_url"
                        as-child
                    >
                        <Link
                            :href="texts.next_page_url ?? ''"
                            :class="{
                                'pointer-events-none opacity-50':
                                    !texts.next_page_url,
                            }"
                            preserve-scroll
                        >
                            Next
                            <ChevronRight />
                        </Link>
                    </Button>
                </div>
            </div>
        </template>

        <ConfirmDialog
            v-model:open="isDeleteOpen"
            title="Delete this text?"
            description="Its mistakes and lookups are also removed from Common Mistakes. It can't be undone."
            confirm-label="Delete text"
            :processing="isDeleting"
            @confirm="deleteText"
        />
    </div>
</template>
