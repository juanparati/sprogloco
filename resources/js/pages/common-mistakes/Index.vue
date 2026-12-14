<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { BookOpen, SpellCheck, Trash2 } from '@lucide/vue';
import { ref } from 'vue';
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { destroy, index } from '@/routes/common-mistakes';

type Period = 'last-90-days' | 'all-time';

type MistakeExample = {
    id: number;
    original: string;
    correction: string;
    explanation: string;
};

type GrammarCategory = {
    category: string;
    label: string;
    count: number;
    examples: MistakeExample[];
};

type VocabularyEntry = {
    dictionary_form: string;
    phrases: string[];
    count: number;
    last_looked_up_at: string;
};

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Common mistakes',
                href: index(),
            },
        ],
    },
});

defineProps<{
    period: Period;
    textCount: number;
    minimumTexts: number;
    grammar: GrammarCategory[];
    vocabulary: VocabularyEntry[];
}>();

function bracedPhrases(phrases: string[]): string {
    return phrases.map((phrase) => '{' + phrase + '}').join(', ');
}

const periods: { value: Period; label: string }[] = [
    { value: 'last-90-days', label: 'Last 90 days' },
    { value: 'all-time', label: 'All time' },
];

const mistakeToDelete = ref<MistakeExample | null>(null);
const isDeleteOpen = ref(false);
const isDeleting = ref(false);

function confirmDelete(mistake: MistakeExample) {
    mistakeToDelete.value = mistake;
    isDeleteOpen.value = true;
}

function deleteMistake() {
    if (!mistakeToDelete.value) {
        return;
    }

    router.visit(destroy(mistakeToDelete.value.id), {
        preserveScroll: true,
        preserveState: true,
        onStart: () => (isDeleting.value = true),
        onFinish: () => (isDeleting.value = false),
        onSuccess: () => (isDeleteOpen.value = false),
    });
}
</script>

<template>
    <Head title="Common mistakes" />

    <div class="flex max-w-4xl flex-col gap-6 p-4">
        <Heading
            title="Common mistakes"
            description="What you get wrong most often and the words you keep looking up"
        />

        <div class="flex flex-wrap items-center justify-between gap-4">
            <div class="flex gap-2">
                <Button
                    v-for="option in periods"
                    :key="option.value"
                    :variant="period === option.value ? 'default' : 'outline'"
                    size="sm"
                    as-child
                >
                    <Link
                        :href="index({ query: { period: option.value } })"
                        preserve-scroll
                    >
                        {{ option.label }}
                    </Link>
                </Button>
            </div>
            <p class="text-sm text-muted-foreground">
                Based on {{ textCount }}
                {{ textCount === 1 ? 'text' : 'texts' }}
            </p>
        </div>

        <p
            v-if="textCount < minimumTexts"
            class="rounded-lg bg-muted/50 p-3 text-sm text-muted-foreground"
        >
            That's too few texts to see real patterns yet. Keep writing, and the
            counts below will start to mean something.
        </p>

        <Tabs default-value="grammar">
            <TabsList>
                <TabsTrigger value="grammar">
                    Grammar ({{ grammar.length }})
                </TabsTrigger>
                <TabsTrigger value="vocabulary">
                    Vocabulary ({{ vocabulary.length }})
                </TabsTrigger>
            </TabsList>

            <TabsContent value="grammar" class="mt-4">
                <div
                    v-if="grammar.length === 0"
                    class="flex flex-col items-center gap-2 rounded-xl border border-dashed p-10 text-center text-sm text-muted-foreground"
                >
                    <SpellCheck class="size-8" />
                    No mistakes recorded in this period.
                </div>

                <ul v-else class="space-y-4">
                    <li
                        v-for="category in grammar"
                        :key="category.category"
                        class="space-y-3 rounded-xl border p-4"
                    >
                        <div class="flex items-center justify-between gap-4">
                            <h2 class="font-medium">{{ category.label }}</h2>
                            <Badge variant="secondary">
                                {{ category.count }}
                                {{ category.count === 1 ? 'time' : 'times' }}
                            </Badge>
                        </div>
                        <ul class="space-y-3">
                            <li
                                v-for="example in category.examples"
                                :key="example.id"
                                class="flex items-start justify-between gap-2"
                            >
                                <div class="space-y-1">
                                    <p class="text-sm">
                                        <del
                                            v-if="example.original"
                                            class="text-muted-foreground"
                                            >{{ example.original }}</del
                                        >
                                        <span
                                            v-if="
                                                example.original &&
                                                example.correction
                                            "
                                        >
                                            →
                                        </span>
                                        <span
                                            v-if="example.correction"
                                            class="font-medium"
                                        >
                                            {{ example.correction }}
                                        </span>
                                    </p>
                                    <p class="text-sm text-muted-foreground">
                                        {{ example.explanation }}
                                    </p>
                                </div>
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    class="shrink-0"
                                    @click="confirmDelete(example)"
                                >
                                    <Trash2 />
                                    <span class="sr-only">Delete mistake</span>
                                </Button>
                            </li>
                        </ul>
                    </li>
                </ul>
            </TabsContent>

            <TabsContent value="vocabulary" class="mt-4">
                <div
                    v-if="vocabulary.length === 0"
                    class="flex flex-col items-center gap-2 rounded-xl border border-dashed p-10 text-center text-sm text-muted-foreground"
                >
                    <BookOpen class="size-8" />
                    No words looked up in this period.
                </div>

                <div v-else class="overflow-hidden rounded-xl border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Danish</TableHead>
                                <TableHead>You wrote</TableHead>
                                <TableHead class="text-right">Times</TableHead>
                                <TableHead class="hidden sm:table-cell">
                                    Last looked up
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow
                                v-for="entry in vocabulary"
                                :key="entry.dictionary_form"
                            >
                                <TableCell class="font-medium">
                                    {{ entry.dictionary_form }}
                                </TableCell>
                                <TableCell
                                    class="whitespace-normal text-muted-foreground"
                                >
                                    {{ bracedPhrases(entry.phrases) }}
                                </TableCell>
                                <TableCell class="text-right">
                                    {{ entry.count }}
                                </TableCell>
                                <TableCell class="hidden sm:table-cell">
                                    {{
                                        new Date(
                                            entry.last_looked_up_at,
                                        ).toLocaleDateString()
                                    }}
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
            </TabsContent>
        </Tabs>

        <ConfirmDialog
            v-model:open="isDeleteOpen"
            title="Delete this mistake?"
            description="It no longer counts in Common Mistakes. The text itself doesn't change."
            confirm-label="Delete mistake"
            :processing="isDeleting"
            @confirm="deleteMistake"
        />
    </div>
</template>
