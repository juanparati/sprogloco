<script setup lang="ts">
import { Copy, Replace } from '@lucide/vue';
import { ref } from 'vue';
import { toast } from 'vue-sonner';
import AlertError from '@/components/AlertError.vue';
import AlternativeProposal from '@/components/AlternativeProposal.vue';
import SpeechPlayer from '@/components/SpeechPlayer.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import type { Alternative, Translation } from '@/types';

defineProps<{
    translation: Translation | null;
    processing: boolean;
    error: string | null;
    speech: { request: () => Promise<Blob>; fileName: string } | null;
    alternative: { request: () => Promise<Alternative> } | null;
}>();

const showChanges = ref(true);

const emit = defineEmits<{
    replaceText: [correctedText: string];
}>();

async function copy(text: string) {
    try {
        await navigator.clipboard.writeText(text);
        toast.success('Copied the corrected text.');
    } catch {
        toast.error("Couldn't copy the text.");
    }
}
</script>

<template>
    <section
        class="flex min-h-64 flex-col gap-6 rounded-xl border p-4"
        aria-live="polite"
    >
        <AlertError v-if="error" :errors="[error]" title="Couldn't translate" />

        <div
            v-if="processing"
            class="flex items-center gap-2 text-sm text-muted-foreground"
        >
            <Spinner />
            Translating… this can take up to a minute.
        </div>

        <template v-if="translation">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <h2 class="text-base font-medium">Corrected text</h2>
                <div class="flex items-center gap-4">
                    <Label class="flex items-center gap-2 text-sm font-normal">
                        <Checkbox
                            :model-value="showChanges"
                            @update:model-value="
                                (value) => (showChanges = value === true)
                            "
                        />
                        Show changes
                    </Label>
                    <Button
                        variant="outline"
                        size="sm"
                        @click="copy(translation.text)"
                    >
                        <Copy />
                        Copy
                    </Button>
                    <Button
                        variant="outline"
                        size="sm"
                        :disabled="processing"
                        title="Put the corrected text in the text box"
                        @click="emit('replaceText', translation.text)"
                    >
                        <Replace />
                        Replace my text
                    </Button>
                </div>
            </div>

            <div
                v-if="showChanges"
                class="flex flex-wrap gap-4 text-xs text-muted-foreground"
            >
                <span class="flex items-center gap-1.5">
                    <span
                        class="size-3 rounded-sm bg-amber-200 dark:bg-amber-500/30"
                    />
                    Corrected
                </span>
                <span class="flex items-center gap-1.5">
                    <span
                        class="size-3 rounded-sm bg-sky-200 dark:bg-sky-500/30"
                    />
                    Translated from your braces
                </span>
                <span>Hover a highlight to see what you wrote.</span>
            </div>

            <!-- The HTML is rendered on the server with raw HTML stripped and every value escaped. -->
            <div
                class="corrected-text"
                :class="{ 'hide-changes': !showChanges }"
                v-html="translation.html"
            />

            <SpeechPlayer
                v-if="speech"
                :key="translation.text"
                :request="speech.request"
                :file-name="speech.fileName"
            />

            <div class="space-y-3">
                <h3 class="text-sm font-medium">
                    Mistakes ({{ translation.mistakes.length }})
                </h3>
                <p
                    v-if="translation.mistakes.length === 0"
                    class="text-sm text-muted-foreground"
                >
                    No mistakes found. Nice work!
                </p>
                <ul v-else class="space-y-3">
                    <li
                        v-for="(mistake, index) in translation.mistakes"
                        :key="index"
                        class="space-y-1 rounded-lg bg-muted/50 p-3"
                    >
                        <Badge variant="secondary">
                            {{ mistake.category_label }}
                        </Badge>
                        <p class="text-sm">
                            <del
                                v-if="mistake.original"
                                class="text-muted-foreground"
                                >{{ mistake.original }}</del
                            >
                            <span v-if="mistake.original && mistake.correction">
                                →
                            </span>
                            <span v-if="mistake.correction" class="font-medium">
                                {{ mistake.correction }}
                            </span>
                        </p>
                        <p class="text-sm text-muted-foreground">
                            {{ mistake.explanation }}
                        </p>
                    </li>
                </ul>
            </div>

            <div v-if="translation.vocabulary.length > 0" class="space-y-3">
                <h3 class="text-sm font-medium">Vocabulary</h3>
                <ul class="space-y-1 text-sm">
                    <li
                        v-for="(lookup, index) in translation.vocabulary"
                        :key="index"
                    >
                        <span class="text-muted-foreground"
                            >{{ '{' }}{{ lookup.phrase }}{{ '}' }}</span
                        >
                        → <span class="font-medium">{{ lookup.danish }}</span>
                        <span
                            v-if="lookup.dictionary_form !== lookup.danish"
                            class="text-muted-foreground"
                        >
                            ({{ lookup.dictionary_form }})
                        </span>
                    </li>
                </ul>
            </div>

            <div v-if="alternative" class="flex flex-col gap-3 border-t pt-4">
                <h3 class="text-sm font-medium">Another way to say it</h3>
                <AlternativeProposal :request="alternative.request" />
            </div>
        </template>

        <p
            v-else-if="!processing && !error"
            class="text-sm text-muted-foreground"
        >
            Your corrected text appears here, with every mistake explained below
            it.
        </p>
    </section>
</template>
