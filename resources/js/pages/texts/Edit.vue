<script setup lang="ts">
import { Head, router, setLayoutProps, useHttp } from '@inertiajs/vue3';
import type { HttpResponse } from '@inertiajs/core';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { toast } from 'vue-sonner';
import InputError from '@/components/InputError.vue';
import TranslationResult from '@/components/TranslationResult.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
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
import { Textarea } from '@/components/ui/textarea';
import { fetchAlternative } from '@/lib/alternative';
import { fetchAudio } from '@/lib/audio';
import { store as proposeAlternative } from '@/routes/alternatives';
import { store as storePrivate } from '@/routes/private-translations';
import { store as speakPrivate } from '@/routes/speech';
import { create, index, show, store, update } from '@/routes/texts';
import { store as speakText } from '@/routes/texts/speech';
import type { EditableText, SelectOption, Translation } from '@/types';

type TranslateResponse = {
    url?: string;
    translation?: Translation;
};

const props = defineProps<{
    text: EditableText | null;
    translation: Translation | null;
    helperLanguages: SelectOption[];
    maxLength: number;
    speech: { enabled: boolean; fileName: string };
}>();

setLayoutProps({
    breadcrumbs: [
        { title: 'Texts', href: index() },
        props.text
            ? { title: props.text.title ?? 'Text', href: show(props.text.id) }
            : { title: 'New text', href: create() },
    ],
});

const form = useHttp<
    { title: string; helper_language: string; body: string },
    TranslateResponse
>({
    title: props.text?.title ?? '',
    helper_language: props.text?.helper_language ?? 'auto',
    body: props.text?.body ?? '',
});

const isPrivate = ref(false);
const translation = ref<Translation | null>(props.translation);
const translationError = ref<string | null>(null);
const hasUnsavedPrivateResult = ref(false);

// Count code points like the server does, so an emoji counts as one character.
const characterCount = computed(() => [...form.body].length);
const isTooLong = computed(() => characterCount.value > props.maxLength);
// Saved texts are read from the server's copy; private texts send their corrected text.
const speech = computed(() => {
    if (!props.speech.enabled || !translation.value) {
        return null;
    }

    const textId = props.text?.id;
    const correctedText = translation.value.text;

    return {
        fileName: props.speech.fileName,
        request:
            textId === undefined
                ? () => fetchAudio(speakPrivate().url, { text: correctedText })
                : () => fetchAudio(speakText(textId).url),
    };
});

// Alternatives are asked for by text, so saved, new and private texts all go one way.
const alternative = computed(() => {
    if (!translation.value) {
        return null;
    }

    const correctedText = translation.value.text;

    return {
        request: () =>
            fetchAlternative(proposeAlternative().url, correctedText),
    };
});

const canTranslate = computed(
    () => form.body.trim() !== '' && !isTooLong.value && !form.processing,
);

function errorMessage(response: HttpResponse): string {
    try {
        const data = JSON.parse(response.data) as { message?: string };

        return data.message ?? 'Translation failed, try again.';
    } catch {
        return 'Translation failed, try again.';
    }
}

function translate() {
    if (!canTranslate.value) {
        return;
    }

    translationError.value = null;

    const isSavedText = props.text !== null;
    const isPrivateText = !isSavedText && isPrivate.value;
    const target = props.text
        ? update(props.text.id)
        : isPrivateText
          ? storePrivate()
          : store();

    form.submit(target, {
        onSuccess: (response) => {
            if (response.url) {
                hasUnsavedPrivateResult.value = false;
                router.visit(response.url);

                return;
            }

            translation.value = response.translation ?? null;
            hasUnsavedPrivateResult.value = isPrivateText;
        },
        onHttpException: (response) => {
            translationError.value = errorMessage(response);
        },
        onNetworkError: () => {
            translationError.value =
                "Couldn't reach SprogLoco. Check your connection and try again.";
        },
    }).catch(() => {
        // Errors are shown through the callbacks above.
    });
}

function replaceText(correctedText: string) {
    const originalText = form.body;
    form.body = correctedText;

    toast.success('Your text now has the corrections.', {
        action: {
            label: 'Undo',
            onClick: () => (form.body = originalText),
        },
    });
}

const leaveMessage =
    'Leave this page? Your private translation is not saved and will be lost.';

let removeBeforeListener: (() => void) | null = null;

function warnBeforeUnload(event: BeforeUnloadEvent) {
    if (hasUnsavedPrivateResult.value) {
        event.preventDefault();
    }
}

onMounted(() => {
    removeBeforeListener = router.on('before', (event) => {
        if (!hasUnsavedPrivateResult.value || event.detail.visit.prefetch) {
            return;
        }

        return window.confirm(leaveMessage);
    });

    window.addEventListener('beforeunload', warnBeforeUnload);
});

onBeforeUnmount(() => {
    removeBeforeListener?.();
    window.removeEventListener('beforeunload', warnBeforeUnload);
});
</script>

<template>
    <Head :title="text ? (text.title ?? 'Text') : 'New text'" />

    <div class="grid gap-6 p-4 lg:grid-cols-2 lg:items-start">
        <form class="flex flex-col gap-5" @submit.prevent="translate">
            <div class="grid gap-2">
                <Label for="title">Title</Label>
                <Input
                    id="title"
                    v-model="form.title"
                    maxlength="255"
                    placeholder="Optional"
                    autocomplete="off"
                />
                <InputError :message="form.errors.title" />
            </div>

            <div class="grid gap-2">
                <Label for="helper_language">Helper language</Label>
                <Select
                    :model-value="form.helper_language"
                    @update:model-value="
                        (value) => (form.helper_language = String(value))
                    "
                >
                    <SelectTrigger id="helper_language" class="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem
                            v-for="language in helperLanguages"
                            :key="language.value"
                            :value="language.value"
                        >
                            {{ language.label }}
                        </SelectItem>
                    </SelectContent>
                </Select>
                <p class="text-sm text-muted-foreground">
                    The language of the words in {braces}. With Auto, each one
                    is detected.
                </p>
                <InputError :message="form.errors.helper_language" />
            </div>

            <div class="grid gap-2">
                <Label for="body">Text</Label>
                <Textarea
                    id="body"
                    v-model="form.body"
                    class="min-h-64"
                    placeholder="Jeg kan lide din {coche rojo}"
                    spellcheck="false"
                />
                <div
                    class="flex flex-wrap justify-between gap-2 text-sm text-muted-foreground"
                >
                    <span>
                        Write in Danish and put words you don't know in
                        {braces}. Markdown works too.
                    </span>
                    <span
                        :class="{
                            'font-medium text-red-600 dark:text-red-500':
                                isTooLong,
                        }"
                    >
                        {{ characterCount.toLocaleString() }} /
                        {{ maxLength.toLocaleString() }}
                    </span>
                </div>
                <InputError :message="form.errors.body" />
            </div>

            <div v-if="!text" class="grid gap-2">
                <Label for="private" class="flex items-center gap-3">
                    <Checkbox
                        id="private"
                        :model-value="isPrivate"
                        @update:model-value="
                            (value) => (isPrivate = value === true)
                        "
                    />
                    <span>Private text</span>
                </Label>
                <p class="text-sm text-muted-foreground">
                    Not stored in SprogLoco. Still sent to the AI provider to
                    translate.
                </p>
            </div>

            <div>
                <Button type="submit" :disabled="!canTranslate">
                    <Spinner v-if="form.processing" />
                    Translate
                </Button>
            </div>
        </form>

        <TranslationResult
            :translation="translation"
            :processing="form.processing"
            :error="translationError"
            :speech="speech"
            :alternative="alternative"
            @replace-text="replaceText"
        />
    </div>
</template>
